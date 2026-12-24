#pragma region animator_parameter.hpp
#pragma once
#include <bit>
#include <cstdint>
#include <string_view>

namespace astralia::update {

inline std::int32_t animator_hash(std::string_view name) {
    std::uint32_t crc = 0xffffffffu;
    for (const unsigned char byte : name) {
        crc ^= byte;
        for (int bit = 0; bit < 8; ++bit) crc = (crc >> 1) ^ ((crc & 1u) ? 0xedb88320u : 0u);
    }
    return std::bit_cast<std::int32_t>(~crc);
}
}

#pragma endregion

#pragma region canonical_names.hpp
#pragma once
#include "update.hpp"
#include <set>
#include <stdexcept>

namespace astralia::update {

inline Json canonical_names(Json contract, const Json& vocabulary, bool reverse = false,
                            Json* reference_fields = nullptr, Json* reference_types = nullptr) {
    using Name = std::string;
    const auto check = [](bool ok) {
        if (!ok) throw std::runtime_error("");
    };
    check(vocabulary.at("schema") == "astralia.canonical-names/1" &&
          vocabulary.at("canonical_build") == contract.at("canonical_build"));
    auto& types = contract.at("messages");
    std::map<Name,Name> names;
    std::map<Name, unsigned> commands;
    for (const auto& p : contract.at("packets"))
        commands.emplace(p.at("canonical_name").get<Name>(), p.at("canonical_cmd_id").get<unsigned>());
    for (const auto& [source, change] : vocabulary.at("messages").items()) {
        const Name dest = change.value("name", source);
        const auto& from = reverse ? dest : source;
        const auto& to = reverse ? source : dest;
        check(!from.empty() && !to.empty() && types.contains(from) && names.emplace(from,to).second);
        if (reference_types && reverse && from != to) (*reference_types)[from] = to;
        check(commands.contains(from) == change.contains("command") &&
              (!commands.contains(from) || change.at("command") == commands.at(from)));
        auto& msg = types.at(from);
        check(msg.at("canonical_name") == from);
        msg["canonical_name"] = to;
        if (!change.contains("fields")) continue;
        const auto& rules = change.at("fields");
        std::set<Name> used;
        size_t matches = 0;
        for (auto& f : msg.at("fields")) {
            auto& label = f.at("canonical_name");
            const Name tag = std::to_string(f.at("canonical_tag").get<unsigned>());
            if (rules.contains(tag)) {
                const auto& rule = rules.at(tag);
                check(rule.is_array() && rule.size()==3 && label == rule.at(reverse ? 1 : 0) &&
                      f.at("type")==rule.at(2));
                if (reference_fields && reverse)
                    (*reference_fields)[from][label.get<Name>()] = rule.at(0);
                label = rule.at(reverse ? 0 : 1);
                ++matches;
            }
            check(!label.get_ref<const Name&>().empty() && used.insert(label.get<Name>()).second);
        }
        check(matches == rules.size());
    }
    const auto resolve = [&](Json& key) {
        const auto it = names.find(key.get_ref<const Name&>());
        if (it != names.end()) key = it->second;
    };
    Json updated = Json::object();
    for (auto& [old, msg] : types.items()) {
        for (auto& f : msg.at("fields"))
            if (f.at("type") == "message") resolve(f.at("type_name"));
        if (msg.contains("embedded_dispatches"))
            for (auto& dispatch : msg.at("embedded_dispatches"))
                for (auto& item : dispatch.at("cases")) resolve(item.at("message"));
        const Name key = msg.at("canonical_name");
        check(!updated.contains(key));
        updated[key] = std::move(msg);
    }
    types = std::move(updated);
    for (auto& p : contract.at("packets")) {
        resolve(p.at("canonical_name"));
        if (!p.contains("rpc_partner_canonical")) continue;

        auto& partner = p.at("rpc_partner_canonical");
        if (!reverse) {
            const Json before = partner;
            resolve(partner);
            if (partner != before) p["reference_rpc_partner"] = before;
        } else if (p.contains("reference_rpc_partner")) {
            resolve(partner);
            check(partner == p.at("reference_rpc_partner"));
            p.erase("reference_rpc_partner");
        }
    }
    resolve(contract.at("packet_head_message"));
    if (reverse) contract.erase("canonical_vocabulary");
    else contract["canonical_vocabulary"] = vocabulary.at("schema");
    return contract;
}

inline Json normalize_reference(const fs::path& workspace, Json contract, bool reverse = false,
                                Json* reference_fields = nullptr, Json* reference_types = nullptr) {
    if (reverse && !contract.contains("canonical_vocabulary")) return contract;
    const auto file = workspace / "update/inputs/canonical-names.json";
    if (!reverse && !fs::is_regular_file(file)) return contract;
    const auto vocabulary = read_json(file);
    if (reverse && contract.at("canonical_vocabulary") != vocabulary.at("schema"))
        throw std::runtime_error("");
    if (!reverse && vocabulary.at("canonical_build") != contract.at("canonical_build")) return contract;
    return canonical_names(std::move(contract), vocabulary, reverse, reference_fields, reference_types);
}
}

#pragma endregion

#pragma region contract.hpp
#pragma once

#include "update.hpp"

#include <google/protobuf/descriptor.pb.h>

#include <map>
#include <set>
#include <string>
#include <vector>

namespace astralia::update {

struct PacketRecord {
    std::string deobf_name;
    std::string raw_name;
    unsigned cmd_id = 0;
    std::string direction;
    std::string proof_tier;
    std::string rpc_partner_deobf;
    std::string rpc_partner_raw;
    std::string rpc_partner_source;
};

struct ProvenanceRecord {
    std::string kind;
    std::string original;
    std::string original_name;
    std::string name;
    std::string grade;
    std::string source;
    double score = 0.0;
    double margin = 0.0;
    bool certified = false;
    std::vector<std::string> alternatives;
};

struct DeobfBundle {
    fs::path root_dir;
    fs::path main_proto;
    std::vector<fs::path> all_protos;
    fs::path packet_ids_path;
    fs::path translations_path;
    fs::path proof_report_path;
    fs::path provenance_path;

    google::protobuf::FileDescriptorSet descriptor_set;
    std::map<std::string, const google::protobuf::DescriptorProto*> messages;
    std::map<std::string, const google::protobuf::EnumDescriptorProto*> enums;
    std::map<std::string, std::string> message_file;

    std::vector<PacketRecord> packets;
    std::map<std::string, std::size_t> packet_by_deobf;
    std::map<std::string, std::size_t> packet_by_raw;
    std::map<unsigned, std::vector<std::size_t>> packets_by_cmd;

    std::map<std::string, std::string> raw_to_deobf;
    std::map<std::string, std::vector<std::string>> deobf_to_raws;
    std::map<std::string, ProvenanceRecord> msg_provenance_by_raw;
    std::map<std::string, ProvenanceRecord> msg_provenance_by_name;
    std::map<std::string, ProvenanceRecord> field_provenance_by_key;
    std::map<std::string, ProvenanceRecord> enum_provenance_by_raw;
    Json proof_report;
};

struct ServerCmdRef {
    unsigned cmd_id = 0;
    std::string file;
    unsigned line = 0;
    std::string symbol;
    std::string comment;
};

DeobfBundle load_deobf_bundle(const fs::path& input, const fs::path& translations_override,
                              const fs::path& staging_dir);

Json build_canonical_contract(const fs::path& workspace, const DeobfBundle& reference_bundle,
                              const fs::path& out_path);

std::string detect_bundle_build(const fs::path& workspace, const fs::path& input,
                                const DeobfBundle& bundle, const std::string& explicit_build);

struct ProfileInputs {
    fs::path translations;
    fs::path against;
    fs::path transforms_json;
    fs::path crypto_json;
    fs::path symbols_json;
    fs::path metadata_path;
    fs::path client_exe;
    fs::path resources_dir;
    fs::path resource_reference;
    fs::path resource_bindings;
    fs::path lua_root;
    bool allow_partial = false;
    fs::path combat_defaults;
};

Json generate_enhanced_profile(const fs::path& workspace, const fs::path& input,
                               const ProfileInputs& extra_inputs,
                               const std::string& build, const fs::path& output,
                               ProfileWorkspace& staging, bool force_overwrite, bool require_combat);

}

#pragma endregion

#pragma region cooking_fires.hpp
#pragma once
#include "gadget_inputs.hpp"
#include "profile_io.hpp"
#include "profile_json.hpp"

#include <algorithm>
#include <array>
#include <cstdint>
#include <filesystem>
#include <fstream>
#include <map>
#include <optional>
#include <set>
#include <string>

#include <nlohmann/json.hpp>

namespace astralia::update {

inline nlohmann::json compile_gadget_interactions(const std::filesystem::path& excel,
                                           const GadgetInputs& gadget_inputs,
                                           GadgetBreakRules* breaks,
                                           nlohmann::json* elemental_rules = nullptr,
                                           nlohmann::json* interaction_states = nullptr,
                                           const std::map<std::string, unsigned>& native_states = {}) {
    using Json = nlohmann::json;
    namespace fs = std::filesystem;
    const auto gadget_dir = gadget_config_directory(excel.parent_path());
    const auto bin = gadget_dir.parent_path();
    const auto ability_dir = bin / "Ability/Temp/GadgetAbilities";
    Json result = Json::object();
    if (!fs::is_directory(gadget_dir) || !fs::is_directory(ability_dir)) {
        return result;
    }

    std::map<std::string, std::set<unsigned>> cooking_prefabs;
    std::map<std::string, std::set<unsigned>> field_prefabs;
    for (const auto& row : gadget_inputs.rows()) {
        const auto id = row.value("id", 0u);
        const auto prefab = row.value("jsonName", std::string{});
        if (id && !prefab.empty()) field_prefabs[prefab].insert(id);
        if (id && !prefab.empty() && row.value("inteeIconName", std::string{}) == "UI_Icon_Intee_Cooking") {
            cooking_prefabs[prefab].insert(id);
        }
    }
    std::map<std::string, std::set<unsigned>> cooking_abilities;
    std::map<std::string, std::set<unsigned>> field_abilities;
    std::map<std::pair<unsigned, unsigned>, std::set<bool>> interactions;
    const auto state_number = [&](const Json& value) -> std::optional<unsigned> {
        if (value.is_number_integer() && value.get<std::int64_t>() >= 0) return value.get<unsigned>();
        if (!value.is_string()) return std::nullopt;
        const auto name = value.get<std::string>();
        const auto found = native_states.find(name);
        if (found == native_states.end()) return std::nullopt;
        return found->second;
    };
    for (const auto& file : fs::directory_iterator(gadget_dir)) {
        if (!file.is_regular_file() || file.path().extension() != ".json") continue;
        const auto& configs = gadget_inputs.at(file.path());
        if (!configs.is_object()) continue;
        for (const auto& [name, config] : configs.items()) {
            const auto field = field_prefabs.find(name);
            const auto prefab = cooking_prefabs.find(name);
            if (field == field_prefabs.end() || !config.is_object()) continue;
            if (interaction_states) {
                for (const auto& action : array_field(object_field(config, "gadgetAction"), "gadgetStateActionList")) {
                    if (action.value("$type", std::string{}) != "ConfigGadgetStateEnableGadgetIntee") continue;
                    const auto state = state_number(action.value("gadgetState", Json(0u)));
                    if (!state) continue;
                    for (const auto id : field->second)
                        interactions[{id, *state}].insert(action.value("enable", false));
                }
            }
            for (const auto& ability : array_field(config, "abilities")) {
                const auto name = ability.value("abilityName", std::string{});
                if (name.empty()) continue;
                field_abilities[name].insert(field->second.begin(), field->second.end());
                if (prefab != cooking_prefabs.end()) cooking_abilities[name].insert(prefab->second.begin(), prefab->second.end());
            }
        }
    }

    const auto params = [](const Json& action) {
        return std::array{action.value("param1", 0), action.value("param2", 0), action.value("param3", 0)};
    };
    const auto uses_state = [](const Json& action, unsigned state) {
        const auto value = action.value("param1", 0);
        return value >= 0 && static_cast<unsigned>(value) == state;
    };
    std::set<unsigned> ambiguous;
    std::size_t unsupported = 0;
    const std::set<std::string> elements{"Fire","Water","Grass","Electric","Ice","Wind","Rock"};
    const auto match_hit = [&](const auto& visit, const Json& predicate, const std::string& hit,
                               const std::string& aura) -> int {
        const auto type = predicate.value("$type", std::string{});
        if (type == "ByHitElement") return predicate.value("element", std::string{}) == hit;
        if (type == "ByHasElement" && predicate.value("target", std::string{}) == "Target")
            return predicate.value("element", std::string{}) == aura;
        if (type != "ByAny" && type != "ByNot" && type != "ByAll") return -1;
        const auto& children = array_field(predicate, "predicates");
        if (!children.is_array() || children.empty()) return -1;
        bool any = false, all = true;
        for (const auto& child : children) {
            const int result = visit(visit, child, hit, aura);
            if (result < 0) return -1;
            any |= result != 0;
            all &= result != 0;
        }
        return type == "ByAny" ? any : type == "ByNot" ? !all : all;
    };
    for (const auto& file : fs::directory_iterator(ability_dir)) {
        if (!file.is_regular_file() || file.path().extension() != ".json") continue;
        ProfileInput input(file.path());
        if (!input) throw std::runtime_error("");
        const auto doc=parse_ability_json(read_profile_bytes(input,file.path()));
        if (!doc.rows.is_array()) continue;
        for (size_t index=0;index<doc.rows.size();++index) {
            const auto& row=doc.rows[index];
            if (!row.is_object())
                throw std::runtime_error("");
            if (!row.contains("Default")) continue;
            const auto& ability = row.at("Default");
            if (breaks && ability.is_object()) breaks->collect(ability);
            const auto name = ability.value("abilityName", std::string{});
            if (breaks && breaks->regional_heaters.contains(name)) {
                auto& rule=breaks->regional_heaters.at(name);
                const auto names=rule.at("activation_modifiers").get<std::set<std::string>>();
                rule.erase("activation_modifiers");
                std::set<unsigned> slots;
                unsigned slot=0;
                for (const auto& key:doc.modifier_keys.at(index)) {
                    if (names.contains(key)) slots.insert(slot);
                    ++slot;
                }
                if (slots.empty() || slots.size()!=names.size())
                    throw std::runtime_error("");
                rule["activation_configs"]=slots;
            }
            const auto gadget = cooking_abilities.find(name);
            const auto field = field_abilities.find(name);
            if (field == field_abilities.end()) continue;
            std::map<std::string, unsigned> attached;
            for (const auto& mixin : array_field(ability, "abilityMixins")) {
                if (mixin.value("$type", std::string{}) != "AttachToGadgetStateMixin") continue;
                const auto modifier = mixin.value("modifierName", std::string{});
                const auto state = state_number(mixin.value("gadgetState", Json(0u)));
                if (!modifier.empty() && state) attached.emplace(modifier, *state);
            }
            const auto& modifiers = object_field(ability, "modifiers");
            if (elemental_rules) {
                const auto compile = [&](const auto& visit, const Json& actions, Json from,
                                         const std::string& aura, bool removed,
                                         const Json& inherited, unsigned depth) -> void {
                    if (depth >= 8) return;
                    for (const auto& action : actions) {
                        const auto type = action.value("$type", std::string{});
                        auto predicates = inherited;
                        for (const auto& predicate : array_field(action, "predicates")) predicates.push_back(predicate);
                        if (type == "Predicated") {
                            const auto target = action.value("target", std::string{});
                            if (!target.empty() && target != "Self" && target != "Target") continue;
                            auto conditions = action.value("targetPredicates", Json::array());
                            if (!conditions.is_array()) continue;
                            auto success = predicates;
                            for (const auto& predicate : conditions) success.push_back(predicate);
                            visit(visit, array_field(action, "successActions"), from, aura, removed, success, depth + 1);
                            if (!conditions.empty()) {
                                predicates.push_back({{"$type", "ByNot"}, {"predicates", std::move(conditions)}});
                                visit(visit, array_field(action, "failActions"), from, aura, removed, predicates, depth + 1);
                            }
                            continue;
                        }
                        const bool lua = type == "ExecuteGadgetLua";
                        if (!lua && type != "ChangeGadgetState") continue;
                        const auto target = action.value(lua ? "param1" : "state", Json(0));
                        const auto resolved = state_number(target);
                        if (!resolved) continue;
                        const unsigned to = *resolved;
                        const bool paired = std::ranges::any_of(attached, [&](const auto& pair) { return pair.second == to; });
                        if ((lua && (!paired || from.is_null())) || from == to) continue;
                        Json hits = Json::array();
                        if (!removed && !predicates.empty()) {
                            const auto physical_matches = std::ranges::all_of(predicates, [&](const auto& p) {
                                return match_hit(match_hit, p, "", aura) == 1;
                            });
                            if (physical_matches) continue;
                            for (const auto& element : elements) {
                                if (std::ranges::all_of(predicates, [&](const auto& p) {
                                    return match_hit(match_hit, p, element, aura) == 1;
                                })) hits.push_back(element);
                            }
                        }
                        if (hits.empty() && !(removed && lua && predicates.empty())) {
                            if (!removed && !predicates.empty()) ++unsupported;
                            continue;
                        }
                        Json rule{{"from", from}, {"to", to}, {"elements", hits}};
                        if (lua) {
                            if (!action.value("param2", Json(0)).is_number_integer()
                                || !action.value("param3", Json(0)).is_number_integer()) continue;
                            rule["params"] = params(action);
                        }
                        for (const auto id : field->second) {
                            auto& rules = (*elemental_rules)[std::to_string(id)];
                            if (std::find(rules.begin(), rules.end(), rule) == rules.end()) rules.push_back(rule);
                        }
                    }
                };
                compile(compile, array_field(ability, "onBeingHit"), nullptr, "", false, Json::array(), 0);
                const auto compile_modifier = [&](const auto& visit, const std::string& modifier,
                                                  unsigned state, std::set<std::string>& visited) -> void {
                    if (!modifiers.contains(modifier) || !visited.insert(modifier).second) return;
                    const auto& data = modifiers.at(modifier);
                    const auto aura = data.value("elementType", std::string{});
                    compile(compile, array_field(data, "onBeingHit"), state, aura, false, Json::array(), 0);
                    compile(compile, array_field(data, "onRemoved"), state, aura, true, Json::array(), 0);
                    for (const auto& action : array_field(data, "onAdded")) {
                        if (action.value("$type", std::string{}) != "AttachModifier"
                            || !array_field(action, "predicates").empty()
                            || action.value("target", std::string{"Self"}) != "Self") continue;
                        visit(visit, action.value("modifierName", std::string{}), state, visited);
                    }
                };
                for (const auto& [modifier, state] : attached) {
                    std::set<std::string> visited;
                    compile_modifier(compile_modifier, modifier, state, visited);
                }
            }
            if (gadget == cooking_abilities.end()) continue;
            for (const auto& [off_modifier, off_state] : attached) {
                if (!modifiers.contains(off_modifier)) continue;
                for (const auto& action : array_field(modifiers.at(off_modifier), "onBeingHit")) {
                    if (action.value("$type", std::string{}) != "ExecuteGadgetLua") continue;
                    const auto& predicates = array_field(action, "predicates");
                    if (!std::ranges::any_of(predicates, [](const auto& predicate) {
                        return predicate.value("$type", std::string{}) == "ByHitElement"
                            && predicate.value("element", std::string{}) == "Fire";
                    })) continue;
                    for (const auto& [on_modifier, on_state] : attached) {
                        if (off_state == on_state || !uses_state(action, on_state) || !modifiers.contains(on_modifier)) continue;
                        const auto& lit = modifiers.at(on_modifier);
                        if (lit.value("elementType", std::string{}) != "Fire") continue;
                        Json rule{{"unlit", off_state}, {"lit", on_state}, {"ignite", params(action)}};
                        for (const auto& removed : array_field(lit, "onRemoved")) {
                            if (removed.value("$type", std::string{}) == "ExecuteGadgetLua" && uses_state(removed, off_state)) {
                                const Json removal = params(removed);
                                if (rule.contains("extinguish") && rule.at("extinguish") != removal) {
                                    ambiguous.insert(gadget->second.begin(), gadget->second.end());
                                }
                                rule["extinguish"] = removal;
                            }
                        }
                        for (const auto id : gadget->second) {
                            const auto key = std::to_string(id);
                            if (result.contains(key) && result.at(key) != rule) ambiguous.insert(id);
                            result[key] = rule;
                        }
                    }
                }
            }
        }
    }
    for (const auto id : ambiguous) result.erase(std::to_string(id));
    if (elemental_rules) {
    }
    if (elemental_rules && interaction_states) {
        for (const auto& [key, choices] : interactions) {
            const auto model = std::to_string(key.first);
            if (choices.size() == 1 && elemental_rules->contains(model))
                (*interaction_states)[model][std::to_string(key.second)] = *choices.begin();
        }
    }
    std::set<unsigned> without_transition;
    for (const auto& [_, ids] : cooking_prefabs) {
        for (const auto id : ids) {
            if (!result.contains(std::to_string(id)) && !ambiguous.contains(id)) without_transition.insert(id);
        }
    }
    if (!without_transition.empty()) {
    }
    return result;
}

}

#pragma endregion

#pragma region encounter_gadgets.hpp
#pragma once

#include "update.hpp"
#include <charconv>
#include <fstream>
#include <set>

namespace astralia::update {

inline Json encounter_target_types(std::istream& input, const std::set<std::string>& required) {
    std::string line, type;
    Json values, result;
    while (std::getline(input, line)) {
        if (line.starts_with("public enum ")) {
            type = line.substr(12, line.find_first_of(" :\t", 12) - 12);
            values = Json::object();
        } else if (!type.empty() && line.starts_with("}")) {
            if (values.contains("Alliance") && values.contains("Enemy") &&
                values.contains("SelfCamp") && values.contains("AllianceIncludeSelf")) {
                if (!result.is_null())
                    throw std::runtime_error("");
                result = std::move(values);
            }
            type.clear();
        } else if (!type.empty() && line.find("public const ") != std::string::npos) {
            const auto prefix = "public const " + type + " ";
            auto start = line.find(prefix);
            if (start == std::string::npos) continue;
            start += prefix.size();
            const auto eq = line.find(" = ", start);
            if (eq == std::string::npos) continue;
            unsigned number;
            auto [end, err] = std::from_chars(line.data() + eq + 3, line.data() + line.size(), number);
            if (err != std::errc{} || end == line.data() + line.size() || (*end != ';' && *end != 'U')) continue;
            const auto key = line.substr(start, eq - start);
            if (values.contains(key) && values.at(key) != number)
                throw std::runtime_error("");
            values[key] = number;
        }
    }
    if (input.bad() || result.is_null())
        throw std::runtime_error("");
    for (const auto& key : required)
        if (!result.contains(key))
            throw std::runtime_error("");
    return result;
}

inline unsigned ability_gadget_born_type(const Json& contract) {
    const auto& types = contract.at("enums").at("GadgetBornType").at("values");
    const auto& direct = types.at("GadgetBornNone");
    if (!direct.is_number_unsigned() || direct > UINT32_MAX ||
        direct == types.at("GadgetBornMonsterDie"))
        throw std::runtime_error("");
    return direct.get<unsigned>();
}

inline Json death_gadget_profile(const fs::path& workspace, fs::path metadata,
                                 const std::set<std::string>& targets) {
    if (targets.empty()) return nullptr;
    if (fs::is_directory(metadata)) {
        if (fs::is_directory(metadata / "metadata")) metadata /= "metadata";
        metadata /= "dump.cs";
    }
    std::ifstream input(metadata);
    require(bool(input));
    const auto contract = read_json(workspace / "update/canonical-contract.json");
    return {{"born_type", ability_gadget_born_type(contract)}, {"target_types", encounter_target_types(input, targets)},
            {"metadata_sha256", sha256(metadata)}};
}
}

#pragma endregion

#pragma region energy_talents.hpp
#pragma once

#include "profile_json.hpp"
#include <map>
#include <string>

namespace astralia::update {

class EnergyTalents {
    using Json = nlohmann::json;
    std::map<std::string, Json> values_;
public:
    explicit EnergyTalents(const Json& constellation) {
        for (const auto& talent : array_field(constellation, "talents")) {
            for (const auto& action : array_field(talent, "actions")) {
                if (action.value("kind", "") != "modify_resolved") continue;
                const auto ability = action.value("ability", "");
                const auto special = action.value("special", "");
                const auto value = action.value("value", Json{});
                if (ability.empty() || special.empty() || !value.is_number()) continue;
                values_[ability][std::to_string(talent.at("talent_id").get<unsigned>())][special] = value;
            }
        }
    }

    static bool modifies_energy(const Json& modifier) {
        return modifier.contains("stamina") || !modifier.at("recharge").empty() || !modifier.at("on_added_effects").empty()
            || !modifier.at("on_removed_effects").empty() || !modifier.at("periodic_effects").empty();
    }

    enum class Kind { Effects, Modifiers };
    bool apply(Json& rows, Kind kind) const {
        bool changed = false;
        for (auto& row : rows) {
            const auto it = values_.find(row.at("ability").get_ref<const std::string&>());
            if (it == values_.end()) continue;
            if (kind == Kind::Modifiers && !modifies_energy(row)) continue;
            for (const auto& [talent, specials] : it->second.items()) {
                auto& resolved = row["talent_specials"][talent];
                for (const auto& [name, value] : specials.items()) {
                    if (resolved.contains(name)) continue;
                    resolved[name] = value;
                    changed = true;
                }
            }
        }
        return changed;
    }
};

}

#pragma endregion

#pragma region gadget_inputs.hpp
#pragma once
#include "update.hpp"
#include <algorithm>
#include <cmath>
#include <future>
#include <map>
#include <optional>
#include <set>

namespace astralia::update {

using GadgetHpFields = std::map<std::string,std::set<double>>;
inline void observe_gadget_hp(GadgetHpFields& fields, const Json& property) {
    if (!property.is_object() || !property.contains("attack")) return;
    for (const auto& [key,value]:property.items()) {
        if (key.size()==11 && std::ranges::all_of(key,[](char c){return c>='A' && c<='Z';})
            && value.is_number() && value>0)
            fields[key].insert(value.get<double>());
    }
}
inline void resolve_gadget_hp(GadgetHpFields& fields) {
    std::erase_if(fields,[](const auto& pair){return pair.second.size()<2;});
}
inline std::optional<double> gadget_property_hp(const GadgetHpFields& fields,const Json& prop) {
    auto it=prop.find("hp");
    if (it==prop.end() && fields.size()==1) it=prop.find(fields.begin()->first);
    if (it==prop.end() || !it->is_number()) return {};
    const auto value=it->get<double>();
    if (!std::isfinite(value) || value<=0) return {};
    return value;
}
struct GadgetBreakRules {
    struct OreAbilityDurability {
        double durability = 0.0;
        std::string element;
    };
    std::set<std::string> native_break_abilities;
    std::map<std::string, OreAbilityDurability> ore_abilities;
    std::map<unsigned,Json> regional_items;
    std::map<std::string,Json> regional_ores, regional_heaters;
    std::string regional_energy_key;
    void collect(const Json& ability);
};

inline fs::path gadget_config_directory(const fs::path& data) {
    const auto directory = data / "_BinOutput/Gadget";
    return fs::is_directory(directory) ? directory : data / "BinOutput/Gadget";
}

class GadgetInputs {
    using Files = std::map<fs::path, Json>;
    std::shared_future<Files> files_;
    std::shared_future<Json> rows_;
public:
    explicit GadgetInputs(const fs::path& resources_root);
    const Json& at(const fs::path& file) const;
    const Json& rows() const { return rows_.get(); }
    std::future<void> release_files();
};
}

#pragma endregion

#pragma region ownership_routes.hpp
#pragma once
#include "contract.hpp"
#include <google/protobuf/descriptor.pb.h>
#include <fstream>

namespace astralia::update {

inline bool append_ownership_route(const DeobfBundle& bundle, const Json& canonical,
        const auto& transforms, Json& packets, Json& messages, Json& diagnostics,
        const std::string& event, const std::string& role) {
    using F = google::protobuf::FieldDescriptorProto;
    auto raw_key = [&](const std::string& raw, const F& field) -> std::string {
        if(field.type()!=F::TYPE_UINT32 || field.label()==F::LABEL_REPEATED)return {};
        auto it=bundle.field_provenance_by_key.find(raw+"#"+std::to_string(field.number()));
        return it==bundle.field_provenance_by_key.end()?std::string():it->second.original_name;
    };
    std::set<std::string> anchors;
    std::set<std::string> unlock_events;
    std::ifstream input(bundle.root_dir.parent_path()/"native"/"client-events.jsonl");
    for(std::string line;std::getline(input,line);) {
        if(line.find(event)==std::string::npos) continue;
        const auto row=Json::parse(line);
        if(row.value("client_event","")!=event)continue;
        const auto raw=row.value("original","");
        if(!bundle.packet_by_raw.contains(raw))continue;
        const auto& packet=bundle.packets.at(bundle.packet_by_raw.at(raw));
        if(packet.direction!="S2C" || !bundle.messages.contains(packet.deobf_name))continue;
        unlock_events.insert(raw);
        for(const auto& f:bundle.messages.at(packet.deobf_name)->field())
            if(auto key=raw_key(raw,f); !key.empty())anchors.insert(key);
    }
    struct List {const PacketRecord* packet; std::string item; const F* list; const F* id;};
    std::vector<List> candidates;
    if(anchors.size()==1) for(const auto& p:bundle.packets) {
        if(p.direction!="S2C" || !bundle.messages.contains(p.deobf_name))continue;
        const auto& msg=*bundle.messages.at(p.deobf_name);
        if(msg.field_size()!=1) continue;
        const auto& list=msg.field(0);
        if(list.type()!=F::TYPE_MESSAGE || list.label()!=F::LABEL_REPEATED)continue;
        auto name=list.type_name();
        if(name.starts_with('.'))name.erase(0,1);
        auto raw=bundle.deobf_to_raws.find(name);
        if(raw==bundle.deobf_to_raws.end() || raw->second.size()!=1 || !bundle.messages.contains(name))continue;
        const auto& child=*bundle.messages.at(name);
        const F* id=nullptr;
        bool valid=true;
        for(const auto& field:child.field()) {
            if(raw_key(raw->second.front(),field)==*anchors.begin() && !id)id=&field;
            else if(field.type()!=F::TYPE_BOOL || field.label()==F::LABEL_REPEATED)valid=false;
        }
        if(valid && id)candidates.push_back({&p,name,&list,id});
    }
    auto& report=diagnostics["ownership_routes"][role];
    report={{"event",event},{"anchor_count",anchors.size()},{"candidates",candidates.size()}};
    if(candidates.size()!=1)return false;
    const auto& [packet,item,list,id]=candidates.front();
    std::set<unsigned> used;
    for(const auto& cp:canonical.at("packets"))used.insert(cp.at("canonical_cmd_id").get<unsigned>());
    for(const auto& wp:packets) {
        if(wp.at("target_cmd_id")==packet->cmd_id) {
            return false;
        }
        used.insert(wp.at("canonical_cmd_id").get<unsigned>());
    }
    unsigned internal=std::numeric_limits<uint16_t>::max();
    while(internal && used.contains(internal))--internal;
    if(!internal)throw std::runtime_error("");

    const auto entry=role+"Entry";
    Json scalar={{"canonical_tag",1},{"target_tag",id->number()},{"kind","scalar"},{"wire_type",0}};
    if(const auto tx=transforms.find({item,id->name()});tx!=transforms.end())
        scalar["target_transform"]=tx->second;
    messages[entry]={{"target_name",item},{"fields",Json::array({scalar})}};
    Json nested={{"canonical_tag",1},{"target_tag",list->number()},{"kind","message"},
                 {"wire_type",2},{"ref_name",entry}};
    messages[role]={{"target_name",packet->deobf_name},{"fields",Json::array({nested})}};
    packets.push_back({{"canonical_name",role},{"canonical_cmd_id",internal},{"message",role},
        {"target_name",packet->deobf_name},{"target_cmd_id",packet->cmd_id},
        {"direction",packet->direction},{"status","event_linked_ownership"}});
    report["target"]=packet->deobf_name;
    report["entry"]=item;

    auto list_key = [&](const std::string& canonical_name) -> std::string {
        if(!messages.contains(canonical_name))return {};
        const auto& m=messages.at(canonical_name);
        const auto target=m.at("target_name").get<std::string>();
        if(!bundle.messages.contains(target) || !bundle.deobf_to_raws.contains(target))return {};
        const auto& raws=bundle.deobf_to_raws.at(target);
        if(raws.size()!=1)return {};
        std::set<std::string> keys;
        for(const auto& f:bundle.messages.at(target)->field()) {
            if(f.label()!=F::LABEL_REPEATED || f.type()!=F::TYPE_UINT32)continue;
            const auto it=bundle.field_provenance_by_key.find(raws.front()+"#"+std::to_string(f.number()));
            if(it!=bundle.field_provenance_by_key.end())keys.insert(it->second.original_name);
        }
        if(keys.size()!=1)return {};
        return *keys.begin();
    };
    auto shared = list_key("AvatarBriefReq");
    auto carries = [&](std::string name) {
        if(!messages.contains(name))return false;
        const auto target=messages.at(name).at("target_name").get<std::string>();
        if(!bundle.messages.contains(target) || !bundle.deobf_to_raws.contains(target))return false;
        const auto& raws=bundle.deobf_to_raws.at(target);
        if(raws.size()!=1)return false;
        for(const auto& f:bundle.messages.at(target)->field()) {
            if(f.label()!=F::LABEL_REPEATED || f.type()!=F::TYPE_UINT32)continue;
            const auto it=bundle.field_provenance_by_key.find(raws.front()+"#"+std::to_string(f.number()));
            if(it!=bundle.field_provenance_by_key.end() && it->second.original_name==shared)return true;
        }
        return false;
    };
    if(!shared.empty() && list_key("AvatarRsp")==shared && carries("AvatarInfo") && carries("SceneAvatarInfo")) {
        for(auto& p:packets) {
            if(p.at("canonical_name")=="AvatarBriefReq")p["status"]="ornament_list_request";
            if(p.at("canonical_name")=="AvatarRsp")p["status"]="ornament_list_response";
        }
        report["selection_list"]="shared_avatar_field";
    }

    std::ifstream changes(bundle.root_dir.parent_path()/"native"/"client-events.jsonl");
    std::set<std::string> notifications;
    for(std::string line;std::getline(changes,line);) {
        if(line.find("AvatarOrnamentChanged")==std::string::npos) continue;
        const auto row=Json::parse(line);
        if(row.value("client_event","")=="AvatarOrnamentChanged")
            notifications.insert(row.value("original",""));
    }
    auto add_route = [&](const PacketRecord& p,const std::string& name,Json fields,bool rebind=false) {
        for (auto& route:packets) if(route.at("target_cmd_id")==p.cmd_id) {
            if(rebind) {
                report["rebound"][name]=route.at("canonical_name");
                route["canonical_name"]=name;
                route["message"]=name;
                route["status"]="event_linked_ownership";
                messages[name]={{"target_name",p.deobf_name},{"fields",std::move(fields)}};
            }
            report[name]=route.at("canonical_name");
            return;
        }
        used.insert(internal);
        while(internal && used.contains(internal))--internal;
        if(!internal)throw std::runtime_error("");
        messages[name]={{"target_name",p.deobf_name},{"fields",std::move(fields)}};
        packets.push_back({{"canonical_name",name},{"canonical_cmd_id",internal},{"message",name},
            {"target_name",p.deobf_name},{"target_cmd_id",p.cmd_id},
            {"direction",p.direction},{"status","event_linked_ownership"}});
        report[name]=p.deobf_name;
    };

    const auto native=bundle.root_dir.parent_path()/"native";
    auto read_rows=[&](const char* file,auto visit) {
        std::ifstream in(native/file);
        for(std::string line;std::getline(in,line);) {
            if(line.empty())continue;
            visit(Json::parse(line));
        }
    };
    std::set<std::string> owners,requests,wear,success;
    std::map<std::string,std::string> consumers;
    read_rows("netpacket-dispatch-evidence.jsonl",[&](const Json& r){
        const auto owner=r.value("module_class","");
        if(!owner.empty())consumers[r.value("original","")]=owner;
        if(!owner.empty() && unlock_events.contains(r.value("original","")))owners.insert(owner);
    });
    read_rows("packet-producer-callers.jsonl",[&](const Json& r){
        for(const auto& key:r.value("diagnostic_keys",Json::array()))
            if(key.value("value","").find("UNABLE_WEAR")!=std::string::npos)
                wear.insert(r.value("original",""));
    });
    read_rows("rpc-eventbus-evidence.jsonl",[&](const Json& r){
        if(r.value("kind","")!="callgraph_context")return;
        for(const auto& literal:r.value("ui_literals",Json::array()))
            if(literal.is_string() && literal.get<std::string>().find("Ornament_ChangeSuccess")!=std::string::npos)
                success.insert(r.value("original",""));
    });
    read_rows("packet-producers.jsonl",[&](const Json& r){
        const auto raw=r.value("original","");
        const auto method=r.value("method","");
        if(owners.size()!=1 || !method.starts_with(*owners.begin()+"$$") ||
           !bundle.packet_by_raw.contains(raw))return;
        const auto& p=bundle.packets.at(bundle.packet_by_raw.at(raw));
        if(p.direction!="C2S" || !bundle.messages.contains(p.deobf_name))return;
        const auto& m=*bundle.messages.at(p.deobf_name);
        if(m.field_size()==1 && raw_key(raw,m.field(0))==*anchors.begin())requests.insert(raw);
    });
    auto scalar_fields=[&](const PacketRecord& p,bool response) {
        Json fields=Json::array();
        for(const auto& f:bundle.messages.at(p.deobf_name)->field()) {
            if(f.label()==F::LABEL_REPEATED)return Json::array();
            const bool selection=raw_key(p.raw_name,f)==*anchors.begin();
            if(!selection && (!response || f.type()!=F::TYPE_INT32))return Json::array();
            Json r={{"canonical_tag",selection?(response?10:14):11},{"target_tag",f.number()},
                {"kind","scalar"},{"wire_type",0}};
            if(const auto tx=transforms.find({p.deobf_name,f.name()});tx!=transforms.end())
                r["target_transform"]=tx->second;
            fields.push_back(r);
        }
        return fields;
    };
    std::set<std::string> selections,unlocks,replies;
    for(const auto& raw:requests)(wear.contains(raw)?selections:unlocks).insert(raw);
    for(const auto& raw:success)
        if(owners.size()==1 && consumers[raw]==*owners.begin() && bundle.packet_by_raw.contains(raw))
            replies.insert(raw);
    if(selections.size()==1 && unlocks.size()==1 && unlock_events.size()==1 && replies.size()==1) {
        const auto& q=bundle.packets.at(bundle.packet_by_raw.at(*unlocks.begin()));
        const auto& s=bundle.packets.at(bundle.packet_by_raw.at(*unlock_events.begin()));
        const auto& equip=bundle.packets.at(bundle.packet_by_raw.at(*selections.begin()));
        const auto& ack=bundle.packets.at(bundle.packet_by_raw.at(*replies.begin()));
        auto result=scalar_fields(s,true);
        auto fields=ack.direction=="S2C" && bundle.messages.contains(ack.deobf_name)
            ? scalar_fields(ack,true) : Json::array();
        auto valid=[](const Json& f){return f.size()==2 && f.front()["canonical_tag"]!=f.back()["canonical_tag"];};
        if(ack.cmd_id!=s.cmd_id && valid(result) && valid(fields)) {
            add_route(q,"OrnamentUnlockRequest",scalar_fields(q,false),true);
            add_route(s,"OrnamentUnlockResult",std::move(result),true);
            add_route(equip,"OrnamentSelectionRequest",scalar_fields(equip,false),true);
            add_route(ack,"OrnamentSelectionResult",std::move(fields),true);
        }
    }
    for (const auto& p:bundle.packets) {
        if(p.direction!="S2C" || !bundle.messages.contains(p.deobf_name))continue;
        const auto& msg=*bundle.messages.at(p.deobf_name);
        if(notifications.size()==1 && notifications.contains(p.raw_name) && msg.field_size()==1 &&
           messages.contains("SceneEntityInfo") && msg.field(0).type()==F::TYPE_MESSAGE &&
           msg.field(0).type_name()=="."+messages.at("SceneEntityInfo").at("target_name").get<std::string>()) {
            add_route(p,"OrnamentEntityRefresh",Json::array({Json{{"canonical_tag",1},
                {"target_tag",msg.field(0).number()},{"kind","message"},{"wire_type",2},{"ref_name","SceneEntityInfo"}}}));
        }
    }
    return true;
}
}

#pragma endregion

#pragma region paired_scalar_roles.hpp
#pragma once
#include "profile_aliases.hpp"
#include <charconv>

namespace astralia::update {

inline std::set<unsigned> count_witnesses(const Json& rows, const fs::path& metadata) {
    std::set<unsigned> tags;
    std::map<uint64_t,std::map<unsigned,unsigned>> methods;
    for (const auto& row : rows) {
        if (row.value("transformed_before_store",true) || !row.contains("parameter_index")) continue;
        const unsigned tag = row.at("field_number");
        if (row.value("parameter_accessor","")=="count" || row.value("producer_label","")=="count")
            tags.insert(tag);
        else methods[row.at("function_rva").get<uint64_t>()][row.at("parameter_index").get<unsigned>()]=tag;
    }
    if (!tags.empty() || metadata.empty() || methods.empty()) return tags;
    std::ifstream in(metadata);
    std::string line;
    std::set<std::string> tokens;
    std::vector<std::pair<unsigned,std::string>> candidates;
    while (std::getline(in,line)) {
        if (line.find("Get: get_count(")!=std::string::npos || line.find("Set: set_count(")!=std::string::npos) {
            const auto end=line.find(" { ");
            if (end!=std::string::npos && end) {
                const auto start=line.find_last_of(" \t",end-1)+1;
                tokens.emplace(line.substr(start,end-start));
            }
        }
        auto pos=line.find("// RVA: 0x");
        if(pos==std::string::npos) continue;
        uint64_t rva{};
        std::from_chars(line.data()+pos+10,line.data()+line.size(),rva,16);
        if(!methods.contains(rva) || !std::getline(in,line)) continue;
        const auto open=line.find('(');
        if(open==std::string::npos || line.substr(0,open).find(" static ")!=std::string::npos) continue;
        unsigned index=0;
        for(auto p=open; (p=line.find("/* MetadataToken:",p))!=std::string::npos; ++p) {
            ++index;
            if(!methods.at(rva).contains(index)) continue;
            auto end=line.find_last_not_of(" \t",p-1);
            auto equal=line.rfind('=',end);
            if (equal!=std::string::npos && equal>line.find_last_of("(,",p))
                end=line.find_last_not_of(" \t",equal-1);
            const auto start=line.find_last_of(" \t",end)+1;
            candidates.emplace_back(methods.at(rva).at(index),line.substr(start,end-start+1));
        }
    }
    for (const auto& [tag,token]:candidates) if(tokens.contains(token)) tags.insert(tag);
    return tags;
}

inline void paired_scalar_roles(ProfileAliases& aliases, const Json& messages, const DeobfBundle& bundle,
                                const fs::path& metadata) {
    const auto producers=bundle.root_dir.parent_path()/"native"/"packet-field-producers.jsonl";
    std::map<std::string,Json> native;
    if (fs::is_regular_file(producers)) {
        std::ifstream input(producers);
        std::string line;
        while (std::getline(input,line)) {
            if(line.empty())continue;
            auto row=Json::parse(line);
            if(row.value("origin","")=="typed-builder-parameter")
                native[row.at("original").get<std::string>()].push_back(row);
        }
    }
    for (const auto& [name,msg]:messages.items()) {
        const auto target=aliases.message(name);
        if(!bundle.packet_by_deobf.contains(target)) continue;
        const auto& req=bundle.packets.at(bundle.packet_by_deobf.at(target));
        if(req.direction!="C2S" || !bundle.messages.contains(req.rpc_partner_deobf)) continue;
        const auto& response=req.rpc_partner_deobf;
        if(!messages.contains(response)) continue;
        std::set<std::string> counts,qualities;
        for(const auto& f:msg.at("fields")){
            const std::string key=f.at("canonical_name");
            if(f.at("type")!="uint32" || f.at("repeated"))continue;
            if(key.ends_with("_count")) counts.insert(key);
            if(key.ends_with("_quality")) qualities.insert(key);
        }
        if(counts.size()!=1 || qualities.size()!=1)continue;
        const auto count=*counts.begin(), quality=*qualities.begin();
        std::set<std::string> echoed;
        for (const auto& f:messages.at(response).at("fields"))
            if(f.at("type")=="uint32" && !f.at("repeated"))
                echoed.insert(f.at("canonical_name").get<std::string>());
        if(echoed!=std::set<std::string>{count,quality}) continue;
        auto index=[&](const std::string& owner,const std::string& raw) {
            std::map<std::string,std::string> fields;
            for(const auto& f:bundle.messages.at(owner)->field()){
                if(f.type()!=google::protobuf::FieldDescriptorProto::TYPE_UINT32 || f.label()==google::protobuf::FieldDescriptorProto::LABEL_REPEATED)continue;
                auto it=bundle.field_provenance_by_key.find(raw+"#"+std::to_string(f.number()));
                if(it!=bundle.field_provenance_by_key.end() && !it->second.original_name.empty())
                    fields[it->second.original_name]=f.name();
            }
            return fields;
        };
        auto left=index(target,req.raw_name),right=index(response,req.rpc_partner_raw);
        std::set<std::string> common;
        for(auto& [raw,field]:left) if(right.contains(raw))common.insert(raw);
        if(common.size()!=2) {
            aliases.diagnostics["unresolved_echoed_scalar_roles"].push_back(
                {{"request",name},{"common",common}});
            continue;
        }
        auto tags=count_witnesses(native[req.raw_name],metadata);
        if(tags.size()!=1) {
            aliases.diagnostics["unresolved_echoed_scalar_roles"].push_back(
                {{"request",name},{"candidates",tags}});
            continue;
        }
        const auto key=req.raw_name+"#"+std::to_string(*tags.begin());
        if(!bundle.field_provenance_by_key.contains(key))continue;
        const auto raw=bundle.field_provenance_by_key.at(key).original_name;
        if(!common.erase(raw)) throw std::runtime_error("");
        for(auto& owner : {name,response}) {
            auto& actual=owner==name ? left:right;
            auto bind=[&](const std::string& role,const std::string& symbol) {
                const auto dst=actual.at(symbol);
                const auto current=aliases.field(owner,role);
                if(current==dst)return;
                for(const auto& field:messages.at(owner).at("fields")) {
                    const std::string displaced=field.at("canonical_name");
                    if(aliases.field(owner,displaced)!=dst)continue;
                    aliases.fields[{owner,displaced}]=current;
                    aliases.fields[{owner,role}]=dst;
                    aliases.decisions.push_back({{"kind","field"},{"canonical",owner+"."+role},
                        {"target",owner+"."+dst}});
                    return;
                }
                throw std::runtime_error("");
            };
            bind(count,raw);
            bind(quality,*common.begin());
        }
    }
}
}

#pragma endregion

#pragma region profile_aliases.hpp
#pragma once

#include "contract.hpp"
#include "profile_json.hpp"
#include <algorithm>
#include <fstream>
#include <string_view>
#include <tuple>

namespace astralia::update {

inline void verify_list_writes(const DeobfBundle& bundle, const Json& sinks) {
    using F = google::protobuf::FieldDescriptorProto;
    for (const auto& [name, descriptor] : bundle.messages) {
        const auto owner = bundle.msg_provenance_by_name.find(name);
        if (owner == bundle.msg_provenance_by_name.end()) continue;
        std::map<std::string,std::string> lists;
        for (const auto& f : descriptor->field()) {
            if (f.label() == F::LABEL_REPEATED && f.type() == F::TYPE_UINT32)
                lists.emplace(f.name(), owner->second.original + "#" + std::to_string(f.number()));
        }
        for (const auto& [role,id] : lists) {
            if (!role.starts_with("unhide_")) continue;
            const auto base = role.substr(sizeof("unhide_")-1);
            if (!lists.contains(base) || !lists.contains("locked_"+base) ||
                !lists.contains("hide_"+base) || !sinks.contains(id) || !sinks.contains(lists.at(base))) continue;
            const auto& activate = sinks.at(lists.at(base));
            const auto& reveal = sinks.at(id);
            if (!activate.contains("callee_polarity") || !reveal.contains("callee_polarity")) continue;
            const auto& a = activate.at("callee_polarity");
            const auto& b = reveal.at("callee_polarity");
            for (const auto& [slot,count] : a.items()) {
                if (count <= 0 || !slot.ends_with("=1") || slot.find("#b")==std::string::npos) continue;
                auto inverse = slot;
                inverse.back() = '0';
                if (a.contains(inverse) || b.contains(slot) || !b.contains(inverse) || b.at(inverse) <= 0) continue;
                throw std::runtime_error("");
            }
        }
    }
}

inline void collect_server_symbols(std::string_view line, std::set<std::string>& symbols) {
    const auto upper = [](char c) { return c >= 'A' && c <= 'Z'; };
    std::size_t start = 0;
    bool candidate = false;
    for (std::size_t i = 0; i < line.size(); ++i) {
        const char c = line[i];
        if (upper(c)) {
            if (start == i) candidate = true;
        } else if (c >= 'a' && c <= 'z') {
            candidate = false;
        } else if (c != '_' && !(c >= '0' && c <= '9')) {
            if (candidate && i - start >= 4) symbols.emplace(line.substr(start, i - start));
            start = i + 1;
            candidate = false;
        }
    }
    if (candidate && line.size() - start >= 4) symbols.emplace(line.substr(start));
}

struct ProfileAliases {
    std::map<std::string, std::string> messages;
    std::map<std::string, std::string> enums;
    std::map<std::pair<std::string, std::string>, std::string> fields;
    Json decisions = Json::array();
    Json issues = Json::object();
    Json diagnostics = Json::object();
    std::set<std::string> blocked;
    std::set<std::pair<std::string,std::string>> deprecated_fields;

    std::string message(const std::string& name) const {
        const auto it = messages.find(name);
        return it == messages.end() ? name : it->second;
    }

    std::string field(const std::string& parent, const std::string& name) const {
        const auto it = fields.find({parent, name});
        return it == fields.end() ? name : it->second;
    }

    static std::string spelling(std::string name) {
        std::erase(name, '_');
        for (char& c : name) if (c >= 'A' && c <= 'Z') c += 'a' - 'A';
        return name;
    }

    static std::string signature(const Json& msg, bool same_build) {
        std::vector<std::string> parts;
        for (auto f : msg.at("fields")) {
            f.erase("requires_transform");
            if (same_build) f.erase("canonical_name");
            else {
                f.erase("canonical_tag");
                f["canonical_name"] = spelling(f.at("canonical_name"));
            }
            parts.push_back(f.dump());
        }
        std::ranges::sort(parts);
        return Json(parts).dump();
    }

    static bool same_type(const Json& a, const Json& b) {
        return a.at("type") == b.at("type") && a.at("repeated") == b.at("repeated") &&
               a.at("is_map") == b.at("is_map") && a.value("type_name", "") == b.value("type_name", "") &&
               a.value("oneof_index", -1) == b.value("oneof_index", -1);
    }

    std::string enum_name(const std::string& name) const {
        const auto it = enums.find(name);
        return it == enums.end() ? name : it->second;
    }

    static std::string unscoped(const std::string& type, const std::string& label) {
        return label.starts_with(type + "_") ? label.substr(type.size() + 1) : label;
    }

    void match_enums(Json& contract, Json& targets, const DeobfBundle& bundle, bool same_build) {
        auto& definitions = contract.at("enums");
        std::map<std::string,std::set<std::string>> candidates, owners;
        for (const auto& [owner, msg] : contract.at("messages").items()) {
            const auto target = message(owner);
            if (!targets.contains(target)) continue;
            for (const auto& cf : msg.at("fields")) {
                if (cf.at("type") != "enum") continue;
                const auto a = cf.at("type_name").get<std::string>();
                for (const auto& tf : targets.at(target).at("fields")) {
                    if (tf.at("type") != "enum" || tf.at("canonical_name") != cf.at("canonical_name") ||
                        tf.at("repeated") != cf.at("repeated")) continue;
                    const auto b = tf.at("type_name").get<std::string>();
                    candidates[a].insert(b);
                    owners[b].insert(a);
                }
            }
        }
        for (auto& [name, rule] : definitions.items()) {
            auto target = name;
            if (!bundle.enums.contains(name)) {
                if (candidates[name].size() != 1) continue;
                target = *candidates[name].begin();
                if (owners[target].size() != 1 || definitions.contains(target) || !bundle.enums.contains(target)) continue;
            }
            const auto& values = rule.at("values");
            const auto& actual = bundle.enums.at(target)->value();
            std::map<std::string,std::vector<std::string>> labels;
            for (const auto& v : actual) labels[unscoped(target,v.name())].push_back(v.name());
            Json translated = Json::object();
            for (const auto& [key,number] : values.items()) {
                const auto& choices = labels[unscoped(name,key)];
                if (choices.size() != 1 || translated.contains(choices.front())) break;
                translated[choices.front()] = number;
            }
            if (translated.size() != values.size()) continue;
            if (name != target) {
                if (translated.empty()) continue;
                const bool extended = translated.size() < static_cast<size_t>(actual.size());
                if (extended) {

                    if (same_build || translated.size() < 2) continue;
                    std::set<int> numbers;
                    if (!std::ranges::all_of(actual, [&](const auto& v) {
                        return labels.at(unscoped(target,v.name())).size() == 1 &&
                            numbers.insert(v.number()).second &&
                            (!translated.contains(v.name()) || translated.at(v.name()) == v.number());
                    })) continue;
                }
                enums.emplace(name,target);
                decisions.push_back({{"kind","enum"},{"canonical",name},{"target",target},
                                     {"reason",extended ? "matching_owner_and_unchanged_enum_subset"
                                                        : "matching_owners_and_all_labels"}});
            }
            for (const auto& [key, _] : values.items()) {
                const auto& matched = labels.at(unscoped(name,key)).front();
                if (key != matched) decisions.push_back({{"kind","enum_value"},{"canonical",name+"."+key},
                    {"target",target+"."+matched},{"reason","enum_scope"}});
            }
            rule["values"] = std::move(translated);
        }
        std::map<std::string,std::string> reverse;
        for (const auto& [a,b] : enums) reverse.emplace(b,a);
        for (auto& msg : targets) for (auto& f : msg.at("fields")) {
            if (f.at("type") != "enum") continue;
            const auto it = reverse.find(f.at("type_name").get<std::string>());
            if (it != reverse.end()) f["type_name"] = it->second;
        }
    }

    void match_oneofs(Json& types, const Json& targets) {
        const auto groups = [](const Json& msg) {
            std::map<int,std::set<std::string>> out;
            for (const auto& f : msg.at("fields"))
                if (f.contains("oneof_index")) out[f.at("oneof_index").get<int>()].insert(f.at("canonical_name"));
            return out;
        };
        for (auto& [name, msg] : types.items()) {
            const auto target = message(name);
            if (!targets.contains(target)) continue;
            const auto left = groups(msg);
            if (left.empty()) continue;
            const auto right = groups(targets.at(target));
            if (left.size() != right.size() || left == right) continue;
            std::map<int,int> permutation;
            for (const auto& [a, members] : left)
                for (const auto& [b, actual] : right)
                    if (members == actual) permutation[a] = b;
            if (permutation.size() != left.size()) continue;
            for (auto& f : msg.at("fields")) if (f.contains("oneof_index"))
                f["oneof_index"] = permutation.at(f.at("oneof_index").get<int>());
            decisions.push_back({{"kind","oneof"},{"canonical",name},{"target",target},
                                 {"reason","identical_member_sets"},{"index_map",permutation}});
        }
    }

    void match_publication(const Json& source, const Json& targets) {
        const std::string enter = "BeyondMatchDownloadEnterReq";
        const std::string refresh = "BeyondLevelDataSaveRefreshReq";
        for (const auto& name : {enter, refresh}) {
            if (!source.contains(name) || messages.contains(name)) continue;
            auto target = name;
            if (!targets.contains(name) && name == enter) target = "BeyondLevelMatchStageChangeReq";
            if (!targets.contains(target) || (target != name && source.contains(target))) continue;
            const auto& src = source.at(name).at("fields");
            const auto& dst = targets.at(target).at("fields");
            if (src.size() != (name == enter ? 2u : 6u) || src.size() != dst.size()) continue;
            const std::string guid = name == enter ? "dungeon_guid" : "guid";
            bool matched_guid = false, valid = true;
            std::string revision, renamed;
            std::set<std::string> used;
            for (const auto& f : src) {
                const auto key = f.at("canonical_name").get<std::string>();
                const bool version = f.at("type") == "uint32" && (name == enter || key == "timestamp");
                const auto match = [&](const Json& t) {
                    const auto& label = t.at("canonical_name");
                    return same_type(f,t) && !f.at("is_map").get<bool>() && !f.at("repeated").get<bool>()
                        && (label == key || (version && (label == "config_id" || label == "timestamp")));
                };
                if (std::ranges::count_if(dst,match) != 1) { valid = false; break; }
                const auto label = std::ranges::find_if(dst,match)->at("canonical_name").get<std::string>();
                if (!used.insert(label).second) { valid = false; break; }
                if (key == guid && f.at("type") == "uint64") matched_guid = true;
                if (version) { revision = key; renamed = label; }
            }
            if (!valid || !matched_guid || revision.empty()) continue;
            if (name != target) messages.emplace(name, target);
            if (revision != renamed) fields[{name,revision}] = renamed;
            if (name != target || revision != renamed)
                decisions.push_back({{"kind","packet"},{"canonical",name},{"target",target},
                    {"reason","published_level_guid_and_revision"},{"revision",renamed}});
        }
    }

    void match_packets(const Json& canonical, const Json& targets, const DeobfBundle& bundle, bool same_build) {
        using Key = std::tuple<std::string, std::string, unsigned>;
        std::map<Key, std::vector<std::string>> left, right;
        const auto& source = canonical.at("messages");
        for (const auto& p : canonical.at("packets")) {
            const auto name = p.at("canonical_name").get<std::string>();
            left[{p.at("direction"), signature(source.at(name), same_build),
                  same_build ? p.at("canonical_cmd_id").get<unsigned>() : 0}].push_back(name);
        }
        for (const auto& p : bundle.packets) {
            if (!targets.contains(p.deobf_name)) continue;
            right[{p.direction, signature(targets.at(p.deobf_name), same_build),
                   same_build ? p.cmd_id : 0}].push_back(p.deobf_name);
        }
        for (const auto& [key, names] : left) {
            const auto found = right.find(key);
            if (names.size() != 1 || found == right.end() || found->second.size() != 1) continue;
            const auto& a = names.front();
            const auto& b = found->second.front();
            if (a == b || source.contains(b)) continue;
            const auto& packet = bundle.packets.at(bundle.packet_by_deobf.at(b));
            if (bundle.packets_by_cmd.at(packet.cmd_id).size() != 1) continue;

            const auto& payload = source.at(a).at("fields");
            const auto prefix = a.substr(0, a.size() - std::min(a.size(), b.size()));
            const bool shortened = !same_build && a.ends_with("Notify") && a.ends_with(b) &&
                b != "Notify" && !prefix.empty() && payload.size() >= 3 &&
                packet.rpc_partner_deobf.empty() &&
                std::ranges::any_of(payload, [&](const Json& f) {
                    return f.at("type") == "uint64" &&
                           spelling(f.at("canonical_name")) == spelling(prefix) + "guid";
                });
            if (targets.contains(a) && !shortened) continue;
            std::string reason = "same_build_cmd_and_tags";
            if (shortened) reason = "unique_notification_layout_and_owner_guid";
            else if (!same_build) {
                reason = "spelling_and_unique_signature";
                if (spelling(a) != spelling(b)) {

                    const auto& pfields = source.at(a).at("fields");
                    const bool has_named_type = std::ranges::any_of(pfields, [](const Json& f) { return f.contains("type_name"); });
                    const bool has_named_msg = std::ranges::any_of(pfields, [](const Json& f) {
                        return f.at("type") == "message" && f.contains("type_name");
                    });
                    const auto it = bundle.msg_provenance_by_name.find(b);
                    const bool prov_match = it != bundle.msg_provenance_by_name.end() && !it->second.certified &&
                        std::ranges::find(it->second.alternatives, a) != it->second.alternatives.end() && has_named_type;
                    auto split_camel_local = [](const std::string& s) {
                        std::vector<std::string> toks;
                        for (std::size_t i = 0; i < s.size();) {
                            std::size_t j = i + 1;
                            while (j < s.size() && !std::isupper(static_cast<unsigned char>(s[j]))) ++j;
                            toks.push_back(s.substr(i, j - i));
                            i = j;
                        }
                        return toks;
                    };
                    const auto ta = split_camel_local(a), tb = split_camel_local(b);
                    const bool same_suffix = !ta.empty() && !tb.empty() && ta.back() == tb.back() &&
                        (ta.back() == "Req" || ta.back() == "Rsp" || ta.back() == "Notify");
                    static const std::set<std::string> generic_pkt_toks = {
                        "Req", "Rsp", "Notify", "Get", "Set", "Info", "Data", "Sync", "All",
                        "Player", "Update", "Change", "List", "Brief", "Detail", "Client", "Server",
                    };
                    bool shares_domain_tok = false;
                    for (const auto& x : ta) {
                        if (generic_pkt_toks.contains(x)) continue;
                        if (std::ranges::find(tb, x) != tb.end()) { shares_domain_tok = true; break; }
                    }
                    const bool shares_prefix2 = ta.size() >= 3 && tb.size() >= 3 && ta[0] == tb[0] && ta[1] == tb[1];
                    const bool has_specific_field = std::ranges::any_of(pfields, [](const Json& f) {
                        const auto fname = f.at("canonical_name").get<std::string>();
                        if (fname.ends_with("_entry_id") || fname.ends_with("_config_id") ||
                            fname.ends_with("_group_id") || fname.ends_with("_type_id")) return false;
                        return std::ranges::count(fname, '_') >= 2;
                    });
                    if (prov_match) {
                        reason = "provenance_and_unique_typed_signature";
                    } else if (same_suffix && has_named_type && shares_domain_tok) {
                        reason = "unique_typed_signature_and_domain_token";
                    } else if (same_suffix && has_named_msg && pfields.size() >= 2) {
                        reason = "unique_multi_field_message_signature";
                    } else if (same_suffix && has_named_msg && pfields.size() == 1 &&
                               !pfields[0].value("is_map", false)) {
                        reason = "unique_single_field_message_signature";
                    } else if (same_suffix && has_specific_field && shares_prefix2) {
                        reason = "unique_domain_field_signature_and_prefix";
                    } else {
                        continue;
                    }
                }
            }
            messages.emplace(a, b);
            decisions.push_back({{"kind","packet"},{"canonical",a},{"target",b},
                                 {"target_cmd_id",packet.cmd_id}});
        }
        if (!same_build) {
            auto split_camel = [](const std::string& s) {
                std::vector<std::string> toks;
                for (std::size_t i = 0; i < s.size();) {
                    std::size_t j = i + 1;
                    while (j < s.size() && !std::isupper(static_cast<unsigned char>(s[j]))) ++j;
                    toks.push_back(s.substr(i, j - i));
                    i = j;
                }
                return toks;
            };
            std::set<std::string> exact_matched_pkts;
            for (const auto& p : canonical.at("packets")) {
                const auto name = p.at("canonical_name").get<std::string>();
                if (targets.contains(name) && bundle.packet_by_deobf.contains(name))
                    exact_matched_pkts.insert(name);
            }
            std::map<std::string, std::size_t> family_prefix_counts;
            for (const auto& name : exact_matched_pkts) {
                const auto toks = split_camel(name);
                if (toks.size() >= 3) ++family_prefix_counts[toks[0] + toks[1]];
            }
            std::map<std::string, std::set<std::string>> cands, owners;
            std::map<std::pair<std::string, std::string>, std::string> cand_reason;
            for (const auto& [key, names] : left) {
                const auto found = right.find(key);
                if (found == right.end()) continue;
                for (const auto& a : names) {
                    if (messages.contains(a) || targets.contains(a)) continue;
                    const auto ta = split_camel(a);
                    if (ta.size() < 3) continue;
                    const auto& pfields = source.at(a).at("fields");
                    const bool has_specific_field = std::ranges::any_of(pfields, [](const Json& f) {
                        const auto fname = f.at("canonical_name").get<std::string>();
                        if (fname.ends_with("_entry_id") || fname.ends_with("_config_id") ||
                            fname.ends_with("_group_id") || fname.ends_with("_type_id")) return false;
                        return std::ranges::count(fname, '_') >= 2;
                    });
                    for (const auto& b : found->second) {
                        if (source.contains(b)) continue;
                        const auto p_it = bundle.packet_by_deobf.find(b);
                        if (p_it == bundle.packet_by_deobf.end()) continue;
                        const auto& pkt = bundle.packets.at(p_it->second);
                        const auto c_it = bundle.packets_by_cmd.find(pkt.cmd_id);
                        if (c_it == bundle.packets_by_cmd.end() || c_it->second.size() != 1) continue;
                        const auto tb = split_camel(b);
                        if (tb.size() < 3) continue;
                        const bool same_suffix = ta.back() == tb.back() &&
                            (ta.back() == "Req" || ta.back() == "Rsp" || ta.back() == "Notify");
                        if (same_suffix && has_specific_field && ta[0] == tb[0] && ta[1] == tb[1]) {
                            cands[a].insert(b);
                            owners[b].insert(a);
                            cand_reason[{a, b}] = "unique_domain_field_signature_and_prefix";
                            continue;
                        }
                        if (ta.size() == tb.size()) continue;
                        const auto& sh = (ta.size() < tb.size()) ? ta : tb;
                        const auto& lg = (ta.size() < tb.size()) ? tb : ta;
                        if (lg.size() != sh.size() + 1) continue;
                        if (sh.front() != lg.front() || sh.back() != lg.back() ||
                            sh[sh.size() - 2] != lg[lg.size() - 2]) continue;
                        bool tail_matches = true;
                        for (std::size_t i = 1; i < sh.size(); ++i) {
                            if (sh[i] != lg[i + 1]) { tail_matches = false; break; }
                        }
                        if (!tail_matches) continue;
                        const std::string fam = lg[0] + lg[1];
                        if (family_prefix_counts[fam] < 2) continue;
                        cands[a].insert(b);
                        owners[b].insert(a);
                        cand_reason[{a, b}] = "family_prefix_token_subsequence_and_signature";
                    }
                }
            }
            for (const auto& [a, bs] : cands) {
                if (bs.size() != 1 || owners.at(*bs.begin()).size() != 1 || messages.contains(a)) continue;
                const auto& b = *bs.begin();
                const auto& pkt = bundle.packets.at(bundle.packet_by_deobf.at(b));
                messages.emplace(a, b);
                decisions.push_back({{"kind","packet"},{"canonical",a},{"target",b},
                                     {"reason",cand_reason.at({a, b})},
                                     {"target_cmd_id",pkt.cmd_id}});
            }
        }
    }

    void match_wait_pairs(const Json& contract, const Json& targets, const DeobfBundle& bundle) {
        using Name = std::string;
        using Pair = std::pair<Name,Name>;
        using Index = std::map<Pair,std::vector<Pair>>;
        const auto& types = contract.at("messages");
        const auto external = contract.value("reference_wait_peers",Json::object());
        const auto& packets = contract.at("packets");
        const auto source = [&](const Name& n) -> const Json& {
            return types.contains(n) ? types.at(n) : external.at(n);
        };
        auto shape = [](const Json& m) {
            std::vector<Name> keys;
            for (const auto& f : m.at("fields")) {
                if (f.contains("type_name") || f.contains("oneof_index") || f.at("repeated").get<bool>() ||
                    f.at("is_map").get<bool>() || f.value("requires_transform",false)) return Name{};
                keys.push_back(f.at("type"));
            }
            std::ranges::sort(keys);
            return keys.empty() ? Name{} : Json(keys).dump();
        };
        Index left,right;
        for (const auto& p : packets) {
            if (p.at("direction")!="C2S" || p.at("rpc_partner_source")!="client_wait_key") continue;
            const Name req=p.at("canonical_name"), rsp=p.at("rpc_partner_canonical");
            if (!external.contains(rsp) && !std::ranges::any_of(packets,[&](const Json& peer){
                return peer.at("canonical_name")==rsp && peer.at("direction")=="S2C" &&
                       peer.at("rpc_partner_source")=="client_wait_key" && peer.at("rpc_partner_canonical")==req;
            })) continue;
            left[{shape(source(req)),shape(source(rsp))}].emplace_back(req,rsp);
        }
        for (const auto& p : bundle.packets) {
            const auto& req=p.deobf_name;
            const auto& rsp=p.rpc_partner_deobf;
            if (p.direction!="C2S" || p.rpc_partner_source!="client_wait_key" ||
                !targets.contains(req) || !targets.contains(rsp) || !bundle.packet_by_deobf.contains(rsp)) continue;
            const auto& peer=bundle.packets.at(bundle.packet_by_deobf.at(rsp));
            if (peer.direction!="S2C" || peer.rpc_partner_source!="client_wait_key" ||
                peer.rpc_partner_deobf!=req || bundle.packets_by_cmd.at(p.cmd_id).size()!=1 ||
                bundle.packets_by_cmd.at(peer.cmd_id).size()!=1) continue;
            right[{shape(targets.at(req)),shape(targets.at(rsp))}].emplace_back(req,rsp);
        }
        for (const auto& [layout, candidates] : left) {
            if (layout.first.empty() || layout.second.empty() || candidates.size()!=1 ||
                !right.contains(layout) || right.at(layout).size()!=1) continue;
            const auto& [req,rsp]=candidates.front();
            const auto& [tq,ts]=right.at(layout).front();
            if ((req==tq && rsp==ts) || messages.contains(req) || messages.contains(rsp)) continue;
            std::map<Name,Name> roles;
            std::map<Pair,Name> changes;
            std::set<Name> echoed;
            bool valid=true, anchor=false;
            for (const auto& [a,b] : {Pair{req,tq},Pair{rsp,ts}}) {
                const auto& src=source(a).at("fields");
                const auto& dst=targets.at(b).at("fields");
                std::set<Name> used;
                for (const auto& f : src) {
                    const Name k=f.at("canonical_name");
                    auto hit=std::ranges::find_if(dst,[&](const Json& t){return t.at("canonical_name")==k;});
                    if (hit==dst.end()) {
                        const auto compatible=[&](const Json& t){return same_type(f,t);};
                        if (k=="retcode" || std::ranges::count_if(src,compatible)!=1 ||
                            std::ranges::count_if(dst,compatible)!=1) {valid=false; break;}
                        hit=std::ranges::find_if(dst,compatible);
                    } else if (a==req && k!="id" && k!="param" && k!="flag") anchor=true;
                    const Name label=hit->at("canonical_name");
                    if (!same_type(f,*hit) || !used.insert(label).second) {valid=false; break;}
                    if (a==req) roles[k]=label;
                    else if (roles.contains(k)) {
                        if (roles.at(k)!=label) {valid=false; break;}
                        echoed.insert(k);
                    }
                    if (label!=k && types.contains(a)) changes[{a,k}]=label;
                }
            }
            if (!valid || (!anchor && echoed.size()<2)) continue;
            messages[req]=tq;
            messages[rsp]=ts;
            fields.insert(changes.begin(),changes.end());
            decisions.push_back({{"kind","rpc_pair"},{"canonical",req},{"target",tq},
                {"canonical_partner",rsp},{"target_partner",ts},{"reason","unique_reciprocal_client_wait_layout"}});
        }
    }

    void match_prefixed_leaves(const Json& types, Json& targets) {
        std::map<std::string, std::set<std::string>> candidates, owners;
        for (const auto& [parent, type] : types.items()) {
            if (!targets.contains(parent) || type.at("fields").size() != 1 ||
                targets.at(parent).at("fields").size() != 1) continue;
            const auto& left = type.at("fields").front();
            const auto& right = targets.at(parent).at("fields").front();
            if (left.at("type") != "message" || right.at("type") != "message" ||
                left.at("is_map") || right.at("is_map") || left.at("repeated") != right.at("repeated") ||
                left.at("canonical_tag") != right.at("canonical_tag")) continue;
            const auto a = left.at("type_name").get<std::string>(), b = right.at("type_name").get<std::string>();
            if (targets.contains(a) || types.contains(b) || !types.contains(a) || !targets.contains(b)) continue;
            candidates[a].insert(b);
            owners[b].insert(a);
        }
        for (const auto& [a, choices] : candidates) {
            if (choices.size() != 1 || messages.contains(a)) continue;
            const auto& b = *choices.begin();
            const auto& lhs = types.at(a).at("fields");
            const auto& rhs = targets.at(b).at("fields");
            if (owners.at(b).size() != 1 || lhs.size() != rhs.size() || lhs.size() < 3) continue;
            std::map<std::string, std::string> names;
            std::set<std::string> suffixes;
            std::set<std::pair<std::string,std::string>> prefixes;
            for (const auto& f : lhs) {
                const auto found = std::ranges::find_if(rhs, [&](const auto& t) {
                    return f.at("canonical_tag") == t.at("canonical_tag") && same_type(f, t);
                });
                if (found == rhs.end() || f.contains("type_name") || f.contains("oneof_index")) break;
                const auto x = f.at("canonical_name").get<std::string>();
                const auto y = found->at("canonical_name").get<std::string>();
                if (x == y) continue;
                const auto i = x.find('_'), j = y.find('_');
                if (i == x.npos || j == y.npos || x.substr(i) != y.substr(j)) break;
                prefixes.emplace(x.substr(0,i), y.substr(0,j));
                suffixes.insert(x.substr(i));
                names[x] = y;
            }
            if (prefixes.size() != 1 || suffixes.size() < 3) continue;
            if (!std::ranges::all_of(lhs, [&](const auto& f) {
                const auto x = f.at("canonical_name").template get<std::string>();
                return !f.contains("type_name") && !f.contains("oneof_index") &&
                    std::ranges::any_of(rhs, [&](const auto& t) {
                        return f.at("canonical_tag") == t.at("canonical_tag") && same_type(f,t) &&
                            t.at("canonical_name") == (names.contains(x) ? names.at(x) : x);
                    });
            })) continue;
            messages[a] = b;
            for (const auto& [key,value] : names) fields[{a,key}] = value;
            for (auto& msg : targets) for (auto& f : msg.at("fields"))
                if (f.at("type") == "message" && f.value("type_name","") == b) f["type_name"] = a;
            decisions.push_back({{"kind","message"},{"canonical",a},{"target",b},
                                 {"reason","same_owner_and_typed_field_suffixes"}});
        }
    }

    void match_owned_children(const Json& types, Json& targets) {
        std::map<std::string,std::set<std::string>> candidates, owners;
        for (const auto& [parent, msg] : types.items()) {
            if (!targets.contains(parent)) continue;
            const auto& dst = targets.at(parent).at("fields");
            for (const auto& a : msg.at("fields")) {
                if (a.at("type")!="message") continue;
                const std::string from=a.at("type_name");
                if (!types.contains(from)) continue;
                bool homonymous_target = false;
                if (targets.contains(from)) {
                    const auto& lhs_f = types.at(from).at("fields");
                    const auto& existing_rhs_f = targets.at(from).at("fields");
                    const bool any_overlap = std::ranges::any_of(lhs_f, [&](const Json& x) {
                        return std::ranges::any_of(existing_rhs_f, [&](const Json& y) {
                            return spelling(x.at("canonical_name")) == spelling(y.at("canonical_name"))
                                && same_type(x, y);
                        });
                    });
                    if (lhs_f.size() < 2 || any_overlap) continue;
                    homonymous_target = true;
                }
                for (const auto& b : dst) {
                    if (b.at("type")!="message") continue;
                    const std::string to=b.at("type_name");
                    if (types.contains(to) || !targets.contains(to)) continue;
                    auto renamed=a;
                    renamed["type_name"]=to;
                    if (!same_type(renamed,b)) continue;
                    if (a.at("is_map")) {
                        if (!from.starts_with(parent+".") || !to.starts_with(parent+".") ||
                            !types.at(from).value("is_map_entry",false) || !targets.at(to).value("is_map_entry",false)) continue;
                    }
                    const bool same_field_name = (a.at("canonical_name") == b.at("canonical_name"));
                    const auto& left=types.at(from);
                    const auto& right=targets.at(to);
                    const bool exact_child_contract =
                        !left.at("fields").empty() && left.at("fields").size()==right.at("fields").size() &&
                        std::ranges::all_of(left.at("fields"),[&](const Json& x) {
                            return std::ranges::count_if(right.at("fields"),[&](const Json& y) {
                                return x.at("canonical_tag")==y.at("canonical_tag") &&
                                       spelling(x.at("canonical_name"))==spelling(y.at("canonical_name")) &&
                                       same_type(x,y);
                            })==1;
                        });
                    const bool all_other_siblings_match =
                        msg.at("fields").size()>=2 && msg.at("fields").size()==dst.size() &&
                        std::ranges::all_of(msg.at("fields"),[&](const Json& x) {
                            return &x==&a || std::ranges::any_of(dst,[&](const Json& y) {
                                return x.at("canonical_name")==y.at("canonical_name") && same_type(x,y);
                            });
                        });
                    const bool child_has_named_type =
                        std::ranges::any_of(left.at("fields"),[](const Json& f){return f.contains("type_name");});
                    if (!a.at("is_map") && !same_field_name) {

                        const bool all_other_siblings_exact_tag =
                            msg.at("fields").size()>=2 && msg.at("fields").size()==dst.size() &&
                            std::ranges::all_of(msg.at("fields"),[&](const Json& x) {
                                return &x==&a || std::ranges::any_of(dst,[&](const Json& y) {
                                    return x.at("canonical_tag")==y.at("canonical_tag") &&
                                           x.at("canonical_name")==y.at("canonical_name") && same_type(x,y);
                                });
                            });
                        if (!a.contains("oneof_index") && a.at("canonical_tag")==b.at("canonical_tag") &&
                            all_other_siblings_exact_tag && child_has_named_type && exact_child_contract) {
                            candidates[from].insert(to);
                            owners[to].insert(from);
                        }
                        continue;
                    }

                    if (!a.at("is_map") && !a.contains("oneof_index") &&
                        left.at("fields").size()>=3 && all_other_siblings_match &&
                        std::ranges::none_of(left.at("fields"),[](const Json& f){
                            return f.contains("type_name") || f.contains("oneof_index");
                        }) && signature(left,false)==signature(right,false)) {
                        candidates[from].insert(to);
                        owners[to].insert(from);
                        continue;
                    }

                    const bool sole_named_container =
                        msg.at("fields").size() == 1 && dst.size() == 1 && same_field_name;
                    if (!a.at("is_map") && !a.contains("oneof_index") &&
                        left.at("fields").size() >= 2 &&
                        (all_other_siblings_match || sole_named_container) && exact_child_contract) {
                        candidates[from].insert(to);
                        owners[to].insert(from);
                        continue;
                    }
                    if (homonymous_target) continue;
                    if (a.at("canonical_tag")!=b.at("canonical_tag")) continue;
                    if (!a.at("is_map") && !a.contains("oneof_index") &&
                        !child_has_named_type && left.at("fields").size()<2)
                        continue;
                    if (!exact_child_contract) continue;
                    candidates[from].insert(to);
                    owners[to].insert(from);
                }
            }
        }
        for (const auto& [from, names] : candidates) {
            if (names.size()!=1 || owners.at(*names.begin()).size()!=1 || messages.contains(from)) continue;
            const auto& to=*names.begin();
            messages[from]=to;
            for (auto& msg : targets) for (auto& f : msg.at("fields"))
                if (f.value("type_name","")==to) f["type_name"]=from;
            decisions.push_back({{"kind","message"},{"canonical",from},{"target",to},
                                 {"reason","same_owner_role_and_child_contract"}});
        }
    }

    void match_record_fields(const Json& types, const Json& targets) {
        for (const auto& [owner, msg] : types.items()) {
            if (messages.contains(owner) || !targets.contains(owner)) continue;
            const auto& src = msg.at("fields");
            const auto& dst = targets.at(owner).at("fields");
            if (src.size() != dst.size() || src.size() < 2) continue;
            const Json* missing_src = nullptr;
            const Json* missing_dst = nullptr;
            std::set<std::string> matched_dst;
            bool ok = true;
            for (const auto& a : src) {
                const std::string name = a.at("canonical_name");
                if (fields.contains({owner, name})) { ok = false; break; }
                const auto hit = std::ranges::find_if(dst, [&](const Json& b) {
                    return b.at("canonical_name") == name &&
                           a.at("canonical_tag") == b.at("canonical_tag") && same_type(a, b);
                });
                if (hit != dst.end()) {
                    matched_dst.insert(name);
                    continue;
                }
                if (missing_src) { ok = false; break; }
                missing_src = &a;
            }
            if (!ok || !missing_src) continue;
            for (const auto& b : dst) {
                const std::string name = b.at("canonical_name");
                if (matched_dst.contains(name)) continue;
                if (missing_dst) { ok = false; break; }
                missing_dst = &b;
            }
            if (!ok || !missing_dst) continue;
            if (missing_src->contains("type_name") || missing_src->contains("oneof_index") ||
                missing_src->at("is_map").get<bool>() || missing_src->at("repeated").get<bool>())
                continue;
            if (missing_src->at("canonical_tag") != missing_dst->at("canonical_tag") ||
                !same_type(*missing_src, *missing_dst))
                continue;
            const std::string key = missing_src->at("canonical_name");
            const std::string alias = missing_dst->at("canonical_name");
            fields[{owner, key}] = alias;
            decisions.push_back({{"kind","field"},{"canonical",owner+"."+key},{"target",owner+"."+alias},
                                 {"reason","complete_sibling_layout_and_tag"}});
        }
    }

    void match_scalar_roles(const Json& types, const Json& targets, const DeobfBundle& bundle) {
        using Name = std::string;
        struct Witness { Name owner, raw; bool anchored; };
        using Role = std::tuple<Name,Name,Name,bool>;
        std::map<Role,std::vector<Witness>> witnesses;
        auto accept = [&](const Name& owner, const Name& a, const Name& b) {
            if (!fields.emplace(std::pair{owner,a}, b).second) return;
            decisions.push_back({{"kind","field"},{"canonical",owner+"."+a},
                                 {"target",owner+"."+b}});
        };
        for (const auto& [owner, msg] : types.items()) {
            if (messages.contains(owner) || !targets.contains(owner)) continue;
            const auto& src = msg.at("fields");
            const auto& dst = targets.at(owner).at("fields");
            if (src.empty() || src.size() != dst.size()) continue;
            std::map<Name,const Json*> left, right;
            for (const auto& t : dst) right.emplace(t.at("canonical_name").get<Name>(), &t);
            bool stable = true, valid = true, distinctive = false;
            for (const auto& f : src) {
                const Name key = f.at("canonical_name");
                if (fields.contains({owner,key})) { valid = false; break; }
                auto hit = right.find(key);
                if (hit == right.end()) { left[key] = &f; continue; }
                if (!same_type(f,*hit->second)) { valid = false; break; }
                stable &= f.at("canonical_tag") == hit->second->at("canonical_tag");
                distinctive |= f.contains("type_name") || f.at("repeated").get<bool>() || f.at("type") == "string";
                right.erase(hit);
            }
            if (!valid || left.empty() || left.size() != right.size()) continue;
            const auto scalar = [](const Json& f) {
                return !f.contains("type_name") && !f.contains("oneof_index") && !f.at("is_map").get<bool>();
            };
            if (left.size() == 1) {
                const auto& [a,f] = *left.begin();
                const auto& [b,t] = *right.begin();
                if (!scalar(*f) || !same_type(*f,*t)) continue;
                const auto unique = [&](const Json& v) { return same_type(*f,v); };
                if (stable && distinctive && src.size() >= 3 &&
                    f->at("canonical_tag") == t->at("canonical_tag") &&
                    std::ranges::count_if(src,unique) == 1) {
                    accept(owner,a,b);
                }
                const auto parent = bundle.msg_provenance_by_name.find(owner);
                if (parent == bundle.msg_provenance_by_name.end()) continue;
                const auto key = parent->second.original + "#" + t->at("canonical_tag").dump();
                const auto item = bundle.field_provenance_by_key.find(key);
                if (item == bundle.field_provenance_by_key.end() || item->second.name != b ||
                    item->second.original_name.empty()) continue;
                const auto& proof = item->second;
                if (src.size() >= 5 && !f->at("repeated").get<bool>() &&
                    (proof.grade == "shadowflow-hist-bipartite-verified" ||
                     (proof.grade == "template-catalog-field-verified" && proof.source.ends_with(":"+owner)))) {
                    accept(owner,a,b);
                }
                witnesses[{a,b,f->at("type"),f->at("repeated")}].push_back(
                    {owner,item->second.original_name,src.size() >= 3});
            } else if (left.size() >= 3 && src.size() >= left.size()+2) {

                auto prefix = [](const Name& s) { return s.substr(0, s.find('_') + 1); };
                const auto from = prefix(left.begin()->first), to = prefix(right.begin()->first);
                if (from.empty() || to.empty() || from == to ||
                    spelling(owner).find(spelling(from)) == Name::npos ||
                    spelling(owner).find(spelling(to)) == Name::npos) continue;
                std::map<Name,Name> matches;
                for (const auto& [key,f] : left) {
                    if (!key.starts_with(from) || !scalar(*f)) break;
                    const auto next = to + key.substr(from.size());
                    if (!right.contains(next) || !same_type(*f,*right.at(next))) break;
                    matches[key] = next;
                }
                if (matches.size() == left.size())
                    for (const auto& [a,b] : matches) accept(owner,a,b);
            }
        }
        for (const auto& [role,rows] : witnesses) {
            if (rows.size() < 2 || !std::ranges::any_of(rows,&Witness::anchored) ||
                !std::ranges::all_of(rows,[&](const Witness& w){ return w.raw == rows.front().raw; })) continue;
            for (const auto& w : rows)
                accept(w.owner,std::get<0>(role),std::get<1>(role));
        }
    }

    void match_eventbus_empty_requests(const Json& canonical, const Json& targets, const DeobfBundle& bundle) {
        if (bundle.root_dir.empty()) return;
        const fs::path eb_path = bundle.root_dir.parent_path() / "native" / "rpc-eventbus-evidence.jsonl";
        std::ifstream eb_in(eb_path);
        if (!eb_in) return;
        std::map<std::string, std::set<std::string>> req_events;
        for (std::string line; std::getline(eb_in, line);) {
            if (line.empty()) continue;
            Json row;
            try { row = parse_profile_json(line); } catch (...) { continue; }
            if (row.value("kind", "") != "rpc_eventbus_pair") continue;
            const auto req_orig = row.value("req_orig", std::string{});
            if (req_orig.empty() || !row.contains("shared_events") || !row.at("shared_events").is_array()) continue;
            auto& evs = req_events[req_orig];
            for (const auto& ev : row.at("shared_events")) {
                if (ev.is_string()) evs.insert(ev.get<std::string>());
            }
        }
        if (req_events.empty()) return;
        const auto& source = canonical.at("messages");
        std::set<std::string> claimed_targets;
        for (const auto& [_, dst] : messages) claimed_targets.insert(dst);
        for (const auto& p : canonical.at("packets")) {
            const auto name = p.at("canonical_name").get<std::string>();
            if (targets.contains(name) && bundle.packet_by_deobf.contains(name)) claimed_targets.insert(name);
        }
        for (const auto& p : canonical.at("packets")) {
            const auto name = p.at("canonical_name").get<std::string>();
            if (messages.contains(name) || targets.contains(name)) continue;
            if (p.value("direction", "") != "C2S") continue;
            if (!source.contains(name) || !source.at(name).at("fields").empty()) continue;
            std::string required_event;
            const auto sfile = p.value("server_file", std::string{});
            const auto ssym = p.value("server_symbol", std::string{});
            if (sfile.ends_with("stygian.rs") && ssym == "RETURN_TO_PREPARATION_REQUEST") {
                required_event = "LeyLineChallengeDungeonContextUpdate";
            }
            if (required_event.empty()) continue;
            std::vector<const PacketRecord*> hits;
            for (const auto& tp : bundle.packets) {
                if (tp.direction != "C2S" || tp.raw_name.empty()) continue;
                if (source.contains(tp.deobf_name) || claimed_targets.contains(tp.deobf_name)) continue;
                const auto tit = targets.find(tp.deobf_name);
                if (tit == targets.end() || !tit->at("fields").empty()) continue;
                const auto cit = bundle.packets_by_cmd.find(tp.cmd_id);
                if (cit == bundle.packets_by_cmd.end() || cit->second.size() != 1) continue;
                const auto eit = req_events.find(tp.raw_name);
                if (eit == req_events.end() || !eit->second.contains(required_event)) continue;
                hits.push_back(&tp);
            }
            if (hits.size() != 1) continue;
            const auto* match = hits.front();
            messages.emplace(name, match->deobf_name);
            claimed_targets.insert(match->deobf_name);
            decisions.push_back({
                {"kind", "packet"},
                {"canonical", name},
                {"target", match->deobf_name},
                {"reason", "unique_empty_req_eventbus_pair"},
                {"shared_event", required_event},
                {"target_cmd_id", match->cmd_id},
            });
        }
    }

    void match_reference_types(const Json& types, Json& targets, const Json& reference) {
        std::map<std::string,std::string> restored;
        for (const auto& [owner, previous] : reference.items()) {
            const std::string prior = previous;
            if (targets.contains(owner) || !types.contains(owner) || types.contains(prior) ||
                !targets.contains(prior) || messages.contains(owner) ||
                std::ranges::any_of(messages,[&](const auto& m){return m.second==prior;})) continue;
            const auto& src = types.at(owner);
            const auto& dst = targets.at(prior);
            if (src.value("is_map_entry",false) != dst.value("is_map_entry",false) ||
                src.at("fields").size() != dst.at("fields").size()) continue;
            restored.emplace(prior,owner);
            messages.emplace(owner,prior);
            decisions.push_back({{"kind","message"},{"canonical",owner},{"target",prior},
                                 {"reason","reference_type_spelling"}});
        }
        for (auto& msg : targets) for (auto& f : msg.at("fields")) {
            if (f.at("type")!="message") continue;
            const auto it=restored.find(f.at("type_name").get<std::string>());
            if (it!=restored.end()) f["type_name"]=it->second;
        }
    }

    void match_reference_fields(const Json& types, const Json& targets, const Json& reference) {
        for (const auto& [owner, names] : reference.items()) {
            if (!types.contains(owner) || !targets.contains(message(owner))) continue;
            const auto& src = types.at(owner).at("fields");
            const auto& dst = targets.at(message(owner)).at("fields");
            std::map<std::string, const Json*> remaining;
            for (const auto& t : dst) remaining.emplace(t.at("canonical_name").get<std::string>(), &t);
            std::map<std::string,std::string> changes;
            bool ok = true;
            for (const auto& f : src) {
                const std::string key = f.at("canonical_name");
                std::string label = key;
                if (names.contains(key) && (!remaining.contains(key) ||
                    (f.at("type")=="message" && !same_type(f,*remaining.at(key)) &&
                     std::ranges::count_if(dst,[&](const Json& t){return same_type(f,t);})==1))) {
                    label = names.at(key);
                    if (std::ranges::any_of(src,[&](const Json& s){return s.at("canonical_name")==label;})) {
                        ok = false;
                        break;
                    }
                    changes[key] = label;
                }
                if (!remaining.contains(label) || !same_type(f,*remaining.at(label))) { ok = false; break; }
                remaining.erase(label);
            }
            if (!ok || changes.empty() || (src.size()==changes.size() && !remaining.empty())) continue;
            for (const auto& [key,label] : changes) {
                if (!fields.emplace(std::pair{owner,key},label).second) continue;
                decisions.push_back({{"kind","field"},{"canonical",owner+"."+key},
                    {"target",message(owner)+"."+label},{"reason","reference_spelling_and_complete_record"}});
            }
        }
    }
    void match_fields(const Json& source, const Json& targets, bool same_build) {
        for (const auto& [name, msg] : source.items()) {
            const auto target = message(name);
            if (!targets.contains(target)) {
                issues["missing_messages"].push_back(name);
                blocked.insert(name);
                continue;
            }
            const auto& lhs = msg.at("fields");
            const auto& rhs = targets.at(target).at("fields");
            std::set<std::string> reserved;
            for (const auto& f : lhs) reserved.insert(field(name,f.at("canonical_name")));
            std::set<std::string> matched_rhs;
            std::vector<const Json*> unmatched_lhs;
            bool has_incompatible = false;
            for (const auto& f : lhs) {
                const auto key = f.at("canonical_name").get<std::string>();
                const auto path = name + "." + key;
                if (fields.contains({name,key})) {
                    matched_rhs.insert(fields.at({name,key}));
                    continue;
                }
                const auto exact = std::ranges::find_if(rhs, [&](const auto& t) { return t.at("canonical_name") == key; });
                if (exact != rhs.end()) {
                    if (!same_type(f, *exact) || (same_build && f.at("canonical_tag") != exact->at("canonical_tag"))) {
                        issues["incompatible_fields"].push_back(path);
                        blocked.insert(name);
                        has_incompatible = true;
                    } else {
                        matched_rhs.insert(key);
                    }
                    continue;
                }
                const auto fits = [&](const Json& t) {
                    return same_type(f, t) && (same_build ? f.at("canonical_tag") == t.at("canonical_tag")
                        : spelling(key) == spelling(t.at("canonical_name")));
                };
                const auto unique = [&](const auto& predicate) {
                    return std::ranges::count_if(lhs, predicate) == 1 && std::ranges::count_if(rhs, predicate) == 1;
                };
                const Json* hit = nullptr;
                std::string reason;
                if (unique(fits)) {
                    hit = &*std::ranges::find_if(rhs, fits);
                    reason = same_build ? "same_build_tag" : "normalized_spelling";
                } else if (!same_build && f.contains("type_name") &&
                           (!f.at("is_map").get<bool>() || messages.contains(f.at("type_name").get<std::string>())) &&
                           lhs.size() == rhs.size()) {

                    const auto typed = [&](const Json& t) { return same_type(f,t); };
                    if (unique(typed) && std::ranges::all_of(lhs, [&](const Json& sibling) {
                        return &sibling == &f || std::ranges::any_of(rhs, [&](const Json& t) {
                            return sibling.at("canonical_name") == t.at("canonical_name") && same_type(sibling,t);
                        });
                    })) {
                        hit = &*std::ranges::find_if(rhs,typed);
                        reason = "unique_reference_and_siblings";
                    }
                }
                if (!hit || reserved.contains(hit->at("canonical_name").get<std::string>())) {
                    unmatched_lhs.push_back(&f);
                    continue;
                }
                const auto actual = hit->at("canonical_name").get<std::string>();
                reserved.insert(actual);
                matched_rhs.insert(actual);
                fields.emplace(std::pair{name,key}, actual);
                decisions.push_back({{"kind","field"},{"canonical",path},{"target",target + "." + actual},
                                     {"reason",reason},{"target_tag",hit->at("canonical_tag")}});
            }
            if (!unmatched_lhs.empty()) {
                static const std::set<std::string> core_envelopes = {
                    "PacketHead", "UnionCmdNotify", "UnionCmd",
                    "QueryRegionListHttpRsp", "QueryCurrRegionHttpRsp",
                    "RegionInfo", "RegionSimpleInfo",
                };
                const bool all_target_matched = (matched_rhs.size() == rhs.size());
                const std::size_t matched_lhs_count = lhs.size() - unmatched_lhs.size();
                const bool none_requires_transform = std::ranges::none_of(unmatched_lhs, [](const Json* f) {
                    return f->value("requires_transform", false);
                });
                const bool genuine_deprecation =
                    !same_build && !has_incompatible && !core_envelopes.contains(name) &&
                    rhs.size() >= 3 && all_target_matched && none_requires_transform &&
                    matched_lhs_count * 4 >= lhs.size() * 3;
                auto is_opaque_beebyte_field = [](const std::string& field_name) {
                    return field_name.size() == 11 && std::ranges::all_of(field_name, [](unsigned char c) {
                        return c >= 'A' && c <= 'Z';
                    });
                };
                auto scalar_shape = [](const Json& f) {
                    return std::tuple<std::string, bool, bool, int>{
                        f.at("type").get<std::string>(),
                        f.value("repeated", false),
                        f.value("is_map", false),
                        f.value("wire_type", -1),
                    };
                };
                bool opaque_canonical_multiset_match = false;
                if (!genuine_deprecation && !same_build && !has_incompatible &&
                    !core_envelopes.contains(name) && matched_lhs_count >= 1 &&
                    none_requires_transform &&
                    std::ranges::all_of(unmatched_lhs, [&](const Json* f) {
                        const auto t = f->at("type").get<std::string>();
                        return t != "message" && t != "enum" &&
                               is_opaque_beebyte_field(f->at("canonical_name").get<std::string>());
                    })) {
                    std::multiset<std::tuple<std::string, bool, bool, int>> lhs_shapes, rhs_shapes;
                    for (const Json* f : unmatched_lhs) lhs_shapes.insert(scalar_shape(*f));
                    for (const auto& r : rhs) {
                        if (!matched_rhs.contains(r.at("canonical_name").get<std::string>()))
                            rhs_shapes.insert(scalar_shape(r));
                    }
                    opaque_canonical_multiset_match = (!lhs_shapes.empty() && lhs_shapes == rhs_shapes);
                }
                bool synthetic_placeholder_scalar_omission = false;
                auto is_synthetic_domain_placeholder = [](const std::string& field_name, const std::string& ftype) {
                    if (ftype == "bool") {
                        return field_name == "flag" || field_name.ends_with("_flag");
                    }
                    static constexpr std::array<std::string_view, 8> suffixes = {
                        "_entry_id_list", "_config_id_list", "_group_id_list", "_type_id_list",
                        "_entry_id", "_config_id", "_group_id", "_type_id",
                    };
                    static constexpr std::array<std::string_view, 4> exacts = {
                        "entry_id", "config_id", "group_id", "type_id",
                    };
                    for (auto e : exacts) if (field_name == e) return true;
                    for (auto s : suffixes) if (field_name.ends_with(s)) return true;
                    return false;
                };
                auto field_shape = [](const Json& f) {
                    return std::tuple<std::string, std::string, bool, bool, int>{
                        f.at("type").get<std::string>(),
                        f.value("type_name", std::string{}),
                        f.value("repeated", false),
                        f.value("is_map", false),
                        f.value("wire_type", -1),
                    };
                };
                auto to_snake_case = [](const std::string& camel) {
                    std::string out;
                    for (std::size_t i = 0; i < camel.size(); ++i) {
                        const unsigned char c = static_cast<unsigned char>(camel[i]);
                        if (std::isupper(c) && i > 0 && camel[i - 1] != '_' &&
                            (std::islower(static_cast<unsigned char>(camel[i - 1])) ||
                             (i + 1 < camel.size() && std::islower(static_cast<unsigned char>(camel[i + 1]))))) {
                            out.push_back('_');
                        }
                        out.push_back(static_cast<char>(std::tolower(c)));
                    }
                    return out;
                };
                auto is_synthetic_typed_placeholder = [&](const Json& f) {
                    if (f.at("type") != "message" || !f.contains("type_name") || f.value("is_map", false)) return false;
                    const std::string fname = f.at("canonical_name").get<std::string>();
                    const std::string expected = to_snake_case(f.at("type_name").get<std::string>()) +
                        (f.value("repeated", false) ? "_list" : "");
                    return fname == expected || (fname.size() < expected.size() && expected.ends_with("_" + fname));
                };
                const bool unmatched_all_plain_scalars = std::ranges::all_of(unmatched_lhs, [](const Json* f) {
                    const auto t = f->at("type").get<std::string>();
                    return t != "message" && t != "enum" && !f->value("is_map", false) && !f->contains("oneof_index");
                });
                const bool unmatched_all_plain_or_msg = std::ranges::all_of(unmatched_lhs, [](const Json* f) {
                    const auto t = f->at("type").get<std::string>();
                    return t != "enum" && !f->value("is_map", false) && !f->contains("oneof_index");
                });
                if (!genuine_deprecation && !opaque_canonical_multiset_match &&
                    !same_build && !has_incompatible && !core_envelopes.contains(name) &&
                    matched_lhs_count >= 4 && matched_lhs_count * 3 >= lhs.size() * 2 &&
                    unmatched_lhs.size() <= 2 && none_requires_transform && unmatched_all_plain_or_msg) {
                    std::map<std::tuple<std::string, std::string, bool, bool, int>, std::size_t> need_shapes;
                    for (const Json* f : unmatched_lhs) ++need_shapes[field_shape(*f)];
                    std::map<std::tuple<std::string, std::string, bool, bool, int>, std::size_t> synth_rhs_shapes;
                    bool non_synth_conflict = false;
                    for (const auto& r : rhs) {
                        const auto rname = r.at("canonical_name").get<std::string>();
                        if (matched_rhs.contains(rname)) continue;
                        const auto shape = field_shape(r);
                        if (!need_shapes.contains(shape)) continue;
                        const bool is_synth = (r.at("type") == "message")
                            ? is_synthetic_typed_placeholder(r)
                            : is_synthetic_domain_placeholder(rname, r.at("type").get<std::string>());
                        if (is_synth) ++synth_rhs_shapes[shape];
                        else non_synth_conflict = true;
                    }
                    if (!non_synth_conflict) {
                        synthetic_placeholder_scalar_omission = std::ranges::all_of(need_shapes, [&](const auto& kv) {
                            const auto it = synth_rhs_shapes.find(kv.first);
                            return it != synth_rhs_shapes.end() && it->second >= kv.second;
                        });
                    }
                }
                if (!genuine_deprecation && !opaque_canonical_multiset_match &&
                    !synthetic_placeholder_scalar_omission &&
                    !same_build && !has_incompatible && !core_envelopes.contains(name) &&
                    matched_lhs_count >= 2 && unmatched_lhs.size() <= 2 &&
                    none_requires_transform && unmatched_all_plain_scalars &&
                    std::ranges::any_of(unmatched_lhs, [&](const Json* f) {
                        return is_synthetic_domain_placeholder(f->at("canonical_name").get<std::string>(), f->at("type").get<std::string>());
                    })) {
                    const bool has_matched_typed = std::ranges::any_of(lhs, [&](const Json& f) {
                        return f.contains("type_name") &&
                               std::ranges::none_of(unmatched_lhs, [&](const Json* u) { return u == &f; });
                    });
                    if (has_matched_typed) {
                        std::multiset<std::tuple<std::string, bool, bool, int>> lhs_shapes, rhs_shapes;
                        for (const Json* f : unmatched_lhs) lhs_shapes.insert(scalar_shape(*f));
                        bool all_rhs_synth = true;
                        for (const auto& r : rhs) {
                            const auto rname = r.at("canonical_name").get<std::string>();
                            if (matched_rhs.contains(rname)) continue;
                            if (!is_synthetic_domain_placeholder(rname, r.at("type").get<std::string>())) {
                                all_rhs_synth = false;
                                break;
                            }
                            rhs_shapes.insert(scalar_shape(r));
                        }
                        if (all_rhs_synth && !lhs_shapes.empty() && lhs_shapes == rhs_shapes) {
                            synthetic_placeholder_scalar_omission = true;
                        }
                    }
                }
                if (genuine_deprecation) {
                    for (const Json* f : unmatched_lhs) {
                        const auto key = f->at("canonical_name").get<std::string>();
                        deprecated_fields.emplace(name, key);
                        diagnostics["deprecated_fields"].push_back({
                            {"message", name},
                            {"field", key},
                            {"canonical_tag", f->at("canonical_tag")},
                            {"reason", "absent_in_target_all_target_fields_matched"},
                        });
                    }
                } else if (opaque_canonical_multiset_match) {
                    for (const Json* f : unmatched_lhs) {
                        const auto key = f->at("canonical_name").get<std::string>();
                        deprecated_fields.emplace(name, key);
                        diagnostics["opaque_canonical_fields_omitted"].push_back({
                            {"message", name},
                            {"field", key},
                            {"canonical_tag", f->at("canonical_tag")},
                            {"reason", "canonical_reference_opaque_beebyte_scalar_multiset_match"},
                        });
                    }
                } else if (synthetic_placeholder_scalar_omission) {
                    for (const Json* f : unmatched_lhs) {
                        const auto key = f->at("canonical_name").get<std::string>();
                        deprecated_fields.emplace(name, key);
                        diagnostics["unverified_synthetic_fields_omitted"].push_back({
                            {"message", name},
                            {"field", key},
                            {"canonical_tag", f->at("canonical_tag")},
                            {"reason", "unmatched_zero_evidence_synthetic_placeholder_scalar"},
                        });
                    }
                } else {
                    for (const Json* f : unmatched_lhs) {
                        const auto key = f->at("canonical_name").get<std::string>();
                        issues["missing_fields"].push_back(name + "." + key);
                    }
                    blocked.insert(name);
                }
            }
        }
    }

    template<class Transforms>
    void select_contract(Json& contract, Json& targets, const DeobfBundle& bundle,
                         const Transforms& transforms, bool same_build, const Json& reference = Json::object(),
                         const Json& reference_types = Json::object()) {
        auto& types = contract.at("messages");
        auto& enums = contract.at("enums");
        auto& packets = contract.at("packets");
        match_packets(contract, targets, bundle, same_build);
        if (!same_build) match_wait_pairs(contract, targets, bundle);
        if (!same_build) match_eventbus_empty_requests(contract, targets, bundle);
        if (!same_build) match_reference_types(types,targets,reference_types);
        if (!same_build) match_publication(types, targets);
        match_enums(contract, targets, bundle, same_build);
        if (!same_build) match_prefixed_leaves(types, targets);
        match_oneofs(types, targets);
        if (!same_build) {
            match_owned_children(types,targets);
            match_reference_fields(types,targets,reference);
            match_record_fields(types,targets);
            match_scalar_roles(types,targets,bundle);
        }
        match_fields(types, targets, same_build);
        std::set<std::string> bad_enums;
        for (const auto& [name, rule] : enums.items()) {
            const auto it = bundle.enums.find(enum_name(name));
            if (it == bundle.enums.end()) {
                issues["missing_enums"].push_back(name);
                bad_enums.insert(name);
                continue;
            }
            std::map<std::string,int> values;
            for (const auto& v : it->second->value()) values.emplace(v.name(),v.number());
            std::map<int,int> mapped, inverse;
            for (const auto& [key, number] : rule.at("values").items()) {
                const int c = number.get<int>();
                if (!values.contains(key)) {
                    issues["missing_enum_values"].push_back(name + "." + key);
                    bad_enums.insert(name);
                    continue;
                }
                const auto t = values.at(key);
                if ((same_build && t != c) || (mapped.contains(c) && mapped.at(c) != t) ||
                    (inverse.contains(t) && inverse.at(t) != c)) {
                    issues["conflicting_enum_values"].push_back(name + "." + key);
                    bad_enums.insert(name);
                }
                mapped[c] = t;
                inverse[t] = c;
            }
        }
        for (const auto& name : bad_enums) enums.erase(name);
        std::map<std::string,std::set<std::string>> dependencies;
        for (const auto& [name, msg] : types.items()) {
            for (const auto& f : msg.at("fields")) {
                const auto key = f.at("canonical_name").get<std::string>();
                if (deprecated_fields.contains({name, key})) continue;
                if (f.value("requires_transform",false) && !transforms.contains({message(name),field(name,key)})) {
                    issues["missing_transforms"].push_back(name + "." + key);
                    blocked.insert(name);
                }
                if (f.contains("type_name")) dependencies[name].insert(f.at("type_name"));
            }
            for (const auto& dispatch : msg.value("embedded_dispatches",Json::array()))
                for (const auto& item : dispatch.at("cases")) dependencies[name].insert(item.at("message"));
        }
        std::map<std::string,std::string> blocked_by;
        static const std::set<std::string> core_envelopes = {
            "PacketHead", "UnionCmdNotify", "UnionCmd",
            "QueryRegionListHttpRsp", "QueryCurrRegionHttpRsp",
            "RegionInfo", "RegionSimpleInfo",
        };
        bool changed;
        do {
            changed = false;
            for (const auto& [name, refs] : dependencies) {
                if (blocked.contains(name)) continue;
                bool msg_blocked = false;
                std::string blocking_ref;
                if (!same_build && !core_envelopes.contains(name)) {

                    const auto& msg_fields = types.at(name).at("fields");
                    std::map<int, std::size_t> oneof_total, oneof_blocked;
                    for (const auto& f : msg_fields) {
                        if (f.at("type") != "message" || !f.contains("oneof_index") || !f.contains("type_name")) continue;
                        const int oi = f.at("oneof_index").get<int>();
                        ++oneof_total[oi];
                        const std::string ref = f.at("type_name").get<std::string>();
                        const std::string key = f.at("canonical_name").get<std::string>();
                        if (deprecated_fields.contains({name, key}) || blocked.contains(ref) || bad_enums.contains(ref))
                            ++oneof_blocked[oi];
                    }
                    std::set<std::string> non_oneof_refs;
                    for (const auto& f : msg_fields) {
                        const std::string key = f.at("canonical_name").get<std::string>();
                        if (deprecated_fields.contains({name, key}) || !f.contains("type_name")) continue;
                        if (!f.contains("oneof_index") || f.at("type") != "message")
                            non_oneof_refs.insert(f.at("type_name").get<std::string>());
                    }
                    for (const auto& dispatch : types.at(name).value("embedded_dispatches", Json::array()))
                        for (const auto& item : dispatch.at("cases"))
                            non_oneof_refs.insert(item.at("message").get<std::string>());
                    for (const auto& ref : refs) {
                        if (!blocked.contains(ref) && !bad_enums.contains(ref)) continue;
                        bool prunable = !non_oneof_refs.contains(ref);
                        std::vector<const Json*> to_prune;
                        if (prunable) {
                            for (const auto& f : msg_fields) {
                                const std::string key = f.at("canonical_name").get<std::string>();
                                if (deprecated_fields.contains({name, key})) continue;
                                if (f.at("type") == "message" && f.value("type_name", "") == ref && f.contains("oneof_index")) {
                                    const int oi = f.at("oneof_index").get<int>();
                                    const std::size_t tot = oneof_total[oi];
                                    const std::size_t blk = oneof_blocked[oi];
                                    if (tot >= 4 && (tot - blk) * 4 >= tot * 3) to_prune.push_back(&f);
                                    else { prunable = false; break; }
                                }
                            }
                        }
                        if (prunable) {
                            for (const Json* f : to_prune) {
                                const std::string key = f->at("canonical_name").get<std::string>();
                                if (deprecated_fields.emplace(name, key).second) {
                                    diagnostics["omitted_oneof_branches"].push_back({
                                        {"message", name},
                                        {"field", key},
                                        {"canonical_tag", f->at("canonical_tag")},
                                        {"blocked_type", ref},
                                        {"reason", "drifted_polymorphic_oneof_branch"},
                                    });
                                }
                            }
                            continue;
                        }
                        msg_blocked = true;
                        blocking_ref = ref;
                        break;
                    }
                } else {
                    for (const auto& ref : refs) {
                        if (!blocked.contains(ref) && !bad_enums.contains(ref)) continue;
                        msg_blocked = true;
                        blocking_ref = ref;
                        break;
                    }
                }
                if (msg_blocked) {
                    issues["blocked_dependencies"].push_back({{"message",name},{"requires",blocking_ref}});
                    blocked_by.emplace(name,blocking_ref);
                    blocked.insert(name);
                    changed = true;
                }
            }
        } while (changed);
        for (const auto& name : blocked) types.erase(name);
        Json retained = Json::array();
        std::map<unsigned,unsigned> claims;
        for (const auto& p : packets) {
            const auto it = bundle.packet_by_deobf.find(message(p.at("canonical_name")));
            if (it != bundle.packet_by_deobf.end()) ++claims[bundle.packets.at(it->second).cmd_id];
        }
        for (const auto& p : packets) {
            const auto name = p.at("canonical_name").get<std::string>();
            const auto it = bundle.packet_by_deobf.find(message(name));
            std::vector<std::string> reasons;
            if (it == bundle.packet_by_deobf.end()) reasons.emplace_back("missing_packet");
            else {
                const auto& t = bundle.packets.at(it->second);
                if (p.at("direction") != t.direction) reasons.emplace_back("direction");
                if (claims.at(t.cmd_id) != 1 || (same_build && t.cmd_id != p.at("canonical_cmd_id")))
                    reasons.emplace_back("cmd_id");
                const auto& src = p.at("rpc_partner_source");
                if ((src == "client_wait_key" || src == "client_operation_context") &&
                    ((t.rpc_partner_source != "client_wait_key" && t.rpc_partner_source != "client_operation_context") ||
                     message(p.at("rpc_partner_canonical")) != t.rpc_partner_deobf))
                    reasons.emplace_back("rpc_partner");
                if (!types.contains(name)) reasons.emplace_back("message_contract");
            }
            if (reasons.empty()) {
                retained.push_back(p);
                continue;
            }
            Json detail={{"name",name},{"reasons",reasons},{"canonical_cmd_id",p.at("canonical_cmd_id")}};

            auto leaf=name;
            while (blocked_by.contains(leaf)) {
                leaf=blocked_by.at(leaf);
                detail["dependency_path"].push_back(leaf);
            }
            if (it!=bundle.packet_by_deobf.end()) {
                const auto& t=bundle.packets.at(it->second);
                detail["target_cmd_id"]=t.cmd_id;
                detail["target_raw_name"]=t.raw_name;
                if (std::ranges::find(reasons,"rpc_partner")!=reasons.end()) {
                    detail["expected_partner"]=message(p.at("rpc_partner_canonical"));
                    detail["expected_source"]=p.at("rpc_partner_source");
                    detail["actual_partner"]=t.rpc_partner_deobf;
                    detail["actual_source"]=t.rpc_partner_source;
                }
            }
            issues["unresolved_packets"].push_back(std::move(detail));
        }
        packets = std::move(retained);
    }
};

}

#pragma endregion

#pragma region profile_io.hpp
#pragma once
#include <cstdint>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

namespace astralia::update {

class ProfileInput {
    std::unique_ptr<std::FILE, decltype(&std::fclose)> handle_;
public:
    explicit ProfileInput(const std::filesystem::path& path)
#ifdef _WIN32
        : handle_(_wfopen(path.c_str(), L"rb"), &std::fclose) {}
#else
        : handle_(std::fopen(path.c_str(), "rb"), &std::fclose) {}
#endif
    explicit operator bool() const noexcept { return bool(handle_); }
    std::FILE* get() const noexcept { return handle_.get(); }
};

inline std::string read_input_bytes(const ProfileInput& input, const std::filesystem::path& file) {
    if (!input) throw std::runtime_error("");
    const auto size = std::filesystem::file_size(file);
    if (size >= std::string{}.max_size())
        throw std::runtime_error("");

    std::string bytes(static_cast<std::size_t>(size) + 1, '\0');
    if (std::fread(bytes.data(), 1, bytes.size(), input.get()) != size ||
        !std::feof(input.get()) || std::ferror(input.get()))
        throw std::runtime_error("");
    bytes.pop_back();
    return bytes;
}

#ifdef ASTRALIA_SHARED_JSON
class ResourceView {
public:
    ResourceView() = default;
    ResourceView(const ResourceView&) = delete;
    ResourceView& operator=(const ResourceView&) = delete;
    ~ResourceView();
    void open(const std::filesystem::path& data, const std::filesystem::path& bindings);
    template<class Char> void arguments(int& argc, Char** argv) {
        if (argc >= 5 && std::filesystem::path(argv[argc-2]) == "--resource-bindings") {
            std::filesystem::path data(argv[1]);
            if (std::filesystem::is_directory(data / "Data")) data /= "Data";
            open(data,argv[argc-1]);
            argc -= 2;
        }
    }
    static std::vector<std::string> command(std::vector<std::string> args);
    static std::string project(const std::filesystem::path& file, std::string bytes);
private:
    bool active_ = false;
};
#endif

inline std::string read_profile_bytes(const ProfileInput& input, const std::filesystem::path& file) {
#ifdef ASTRALIA_SHARED_JSON
    return ResourceView::project(file,read_input_bytes(input,file));
#else
    return read_input_bytes(input,file);
#endif
}

template<class Parser>
auto read_resource_document(const std::filesystem::path& file,Parser parse) {
    namespace fs=std::filesystem;
    using Document=decltype(parse(std::string{}));
    if (ProfileInput input(file); input) return parse(read_profile_bytes(input,file));
    if (fs::exists(file)) throw std::runtime_error("");
    if (!file.filename().string().ends_with(".combined.json")) return Document(nullptr);
    const auto directory=file.parent_path()/file.stem().stem();
    if (!fs::is_directory(directory)) return Document(nullptr);
    auto result=Document::object();
    for (const auto& part:fs::directory_iterator(directory)) {
        if (!part.is_regular_file() || part.path().extension()!=".json") continue;
        ProfileInput input(part.path());
        if (!input) throw std::runtime_error("");
        result[part.path().filename().string()]=parse(read_profile_bytes(input,part.path()));
    }
    return result;
}

inline std::filesystem::path find_helper_binary(const std::filesystem::path& workspace,
                                               std::filesystem::path name) {
    namespace fs = std::filesystem;
#ifdef _WIN32
    if (!name.has_extension()) name += ".exe";
#endif
    for (const auto& dir : {workspace / "target/update/bin", fs::current_path()}) {
        if (fs::is_regular_file(dir / name)) return dir / name;
    }
    return {};
}

#ifdef _WIN32
inline constexpr auto combat_compiler = "compile-combat-resources.exe";
#else
inline constexpr auto combat_compiler = "compile-combat-resources";
#endif

inline bool write_profile_header(const std::filesystem::path& path, const std::string& bytes) {
    ProfileInput current(path);
    if (current && read_profile_bytes(current, path) == bytes) return true;
    std::ofstream file(path, std::ios::binary);
    file << bytes;
    file.close();
    return bool(file);
}
}

#pragma endregion

#pragma region profile_jobs.hpp
#pragma once
#include <filesystem>
#include <nlohmann/json.hpp>
#include <stdexcept>
#include <string>
#include <vector>
#include <algorithm>
#include <atomic>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <functional>
#include <future>
#include <set>
#include <thread>
#include <type_traits>
#include <utility>

namespace astralia::update {
namespace fs = std::filesystem;
using Json = nlohmann::json;

template<class Work>
void profile_for(std::size_t count, unsigned limit, const Work& work) {
    if (!count) return;
    const auto workers = std::min<std::size_t>(count,
        std::max(1u, std::min(limit, std::thread::hardware_concurrency())));
    std::atomic_size_t next{0};
    std::vector<std::exception_ptr> errors(count);
    auto consume = [&] {
        for (;;) {
            const auto i = next.fetch_add(1, std::memory_order_relaxed);
            if (i >= count) return;
            try { work(i); } catch (...) {
                errors[i] = std::current_exception();
                return;
            }
        }
    };
    std::vector<std::future<void>> tasks;
    for (std::size_t i = 1; i < workers; ++i)
        tasks.emplace_back(std::async(std::launch::async, consume));
    consume();
    for (auto& task : tasks) task.get();
    for (const auto& error : errors) if (error) std::rethrow_exception(error);
}

using ProfileJob = std::function<void(Json&)>;

template<class Decode, class Consume>
void process_profile_files(const std::vector<fs::path>& files, const Decode& decode, const Consume& consume) {
    using Document = std::invoke_result_t<Decode, const fs::path&>;
    constexpr std::uintmax_t batch_bytes = 8 * 1024 * 1024;
    for (std::size_t first = 0; first < files.size();) {
        std::size_t end = first;
        std::uintmax_t bytes = 0;
        while (end < files.size() && end - first < 64) {
            const auto size = fs::file_size(files[end]);
            if (end != first && size > batch_bytes - bytes) break;
            bytes += size;
            ++end;
            if (bytes >= batch_bytes) break;
        }
        std::vector<Document> decoded(end - first);
        profile_for(decoded.size(), 3, [&](std::size_t i) {
            const auto& file = files[first + i];
            try {
                decoded[i] = decode(file);
            } catch (const std::exception& error) {
                throw std::runtime_error("");
            }
        });
        for (auto& doc : decoded) {
            consume(files[first], std::move(doc));
            ++first;
        }
    }
}

inline void compile_groups(Json& summary, const std::vector<ProfileJob>& groups) {
    std::vector<Json> results(groups.size(), Json::object());
    profile_for(groups.size(), 6, [&](std::size_t i) {
        groups[i](results[i]);
    });
    std::set<std::string> keys;
    for (const auto& result : results) {
        for (const auto& [key, _] : result.items()) {
            if (summary.contains(key) || !keys.insert(key).second)
                throw std::runtime_error("");
        }
    }
    for (auto& result : results) {
        for (auto& [key, value] : result.items()) {
            summary[key] = std::move(value);
        }
    }
}
}

#pragma endregion

#pragma region profile_json.hpp
#pragma once

#include <nlohmann/json.hpp>
#include <cstdint>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace astralia::update {

inline const nlohmann::json* resource_member(const nlohmann::json& row,std::string_view key) {
    if (!row.is_object()) return nullptr;
    auto component=row.find(key);
    const auto alternate=row.find("_"+std::string(key));
    if (component==row.end()) component=alternate;
    else if (alternate!=row.end() && *component!=*alternate) throw std::runtime_error("");
    return component==row.end()?nullptr:&*component;
}

template<class Value>
Value resource_value(const nlohmann::json& row,std::string_view key,Value fallback) {
    const auto component=resource_member(row,key);
    return component?component->get<Value>():fallback;
}

inline std::optional<double> coordinate(const nlohmann::json& row,std::string_view key) {
    const auto component=resource_member(row,key);
    if (!component) return {};
    return component->get<double>();
}

inline double axis_value(const nlohmann::json& row,std::string_view key) {
    return coordinate(row,key).value_or(0.);
}

inline const nlohmann::json& borrowed_field(const nlohmann::json& row, std::string_view key,
                                              const nlohmann::json& empty) {
    if (!row.is_object()) (void)row.value(key, empty);
    const auto it = row.find(key);
    return it == row.end() ? empty : *it;
}

inline const nlohmann::json& array_field(const nlohmann::json& row, std::string_view key) {
    static const auto empty = nlohmann::json::array();
    return borrowed_field(row, key, empty);
}
inline const nlohmann::json& object_field(const nlohmann::json& row, std::string_view key) {
    static const auto empty = nlohmann::json::object();
    return borrowed_field(row, key, empty);
}
const nlohmann::json& array_field(const nlohmann::json&&, std::string_view) = delete;
const nlohmann::json& object_field(const nlohmann::json&&, std::string_view) = delete;

class ProfileText {
    struct Entry {
        std::uint64_t hash;
        std::size_t start, length;
    };
    std::vector<Entry> index_;
    std::string text_;

    nlohmann::json original_;
    bool compact_ = false;
    std::string_view view(const Entry& entry) const {
        return std::string_view(text_).substr(entry.start, entry.length);
    }
public:
    ProfileText() = default;
    explicit ProfileText(const std::string& bytes);
    bool is_object() const { return compact_ || original_.is_object(); }
    std::size_t hash_count() const { return index_.size(); }
    std::optional<std::string_view> by_hash(std::uint64_t hash) const;
    std::optional<std::string_view> label(const std::string& key) const;
    bool contains(const std::string& key) const {
        return compact_ ? label(key).has_value() : original_.contains(key);
    }
    std::string value(const std::string& key, const std::string& fallback) const;
    template<class Visitor>
    void visit_strings(Visitor visit) const {
        for (const auto& entry : index_) visit(entry.hash, view(entry));
    }
};

struct AbilityDocument {
    nlohmann::json rows;

    std::vector<std::string> source_keys;
    std::vector<std::vector<std::string>> modifier_keys;
};

#if defined(ASTRALIA_SHARED_JSON) || defined(ASTRALIA_JSON_IMPLEMENTATION)
nlohmann::json parse_profile_json(const std::string& bytes, bool exceptions = true);
AbilityDocument parse_ability_json(const std::string& bytes);
#else

inline nlohmann::json parse_profile_json(const std::string& bytes, bool exceptions = true) {
    return nlohmann::json::parse(bytes, nullptr, exceptions);
}
#endif

#if !defined(ASTRALIA_SHARED_JSON) || defined(ASTRALIA_JSON_IMPLEMENTATION)
inline AbilityDocument read_ordered_abilities(const std::string& bytes) {
    const auto ordered = nlohmann::ordered_json::parse(bytes);
    AbilityDocument result;
    result.rows = nlohmann::json(ordered);
    if (ordered.is_array() || ordered.is_object()) {
        result.modifier_keys.reserve(ordered.size());
        for (const auto& [key, row] : ordered.items()) {
            if (ordered.is_object()) result.source_keys.push_back(key);
            auto& keys = result.modifier_keys.emplace_back();
            if (!row.contains("Default")) continue;
            const auto& def = row.at("Default");
            if (!def.contains("modifiers")) continue;
            for (const auto& item : def.at("modifiers").items()) keys.push_back(item.key());
        }
    }
    return result;
}
#endif
#if !defined(ASTRALIA_SHARED_JSON) && !defined(ASTRALIA_JSON_IMPLEMENTATION)
inline AbilityDocument parse_ability_json(const std::string& bytes) {
    return read_ordered_abilities(bytes);
}
#endif

}

#ifdef ASTRALIA_SHARED_JSON

extern template std::string nlohmann::basic_json<>::dump(int, char, bool, nlohmann::json::error_handler_t) const;
#endif

#pragma endregion

#pragma region profile_metadata.hpp
#pragma once
#define ASTRALIA_BAG_FIELDS_ONLY
#include "update/bag.cpp"
#undef ASTRALIA_BAG_FIELDS_ONLY
#define ASTRALIA_METADATA_ONLY
#include "commands/src/astralia_build.hpp"
#undef ASTRALIA_METADATA_ONLY
#if defined(ASTRALIA_PROFILE_METADATA) || defined(ASTRALIA_WARDROBE)
#include <nlohmann/json.hpp>
#include <charconv>
#include <filesystem>
#include <fstream>
#include <map>
#include <regex>
#include <set>
#include <tuple>
#include <vector>

namespace astralia::mizuki::profile {
namespace fs = std::filesystem;
using Json = nlohmann::json;
inline std::string trim_ascii(std::string s) {
    const auto first = s.find_first_not_of(" \t\r\n");
    if (first == std::string::npos)
        return {};
    const auto last = s.find_last_not_of(" \t\r\n");
    return s.substr(first, last - first + 1);
}
struct ClientUiSymbols {
    unsigned tutorial_id = 0;
    std::string bag_accessors;
    std::string bag_new_fields;
    std::string minimap_property;
    std::map<std::string, std::string> stage_chrome_properties;
    std::string option_text;
    std::string option_key_container;
    std::string option_action_button;
    std::string sprite_by_hash;
    std::string wish_title_property;
    std::string wish_panel_root, wish_tab_grid;
    std::string wish_panel_getter, wish_grid_getter;
    std::string element_owner, element_getter, element_enum, panel_element_setter;
    std::string element_color, wish_icon_hash, wish_slots, wish_element_image;
    std::string element_asset_type, element_members;
    std::string prefab_owner, prefab_load, prefab_destroy, prefab_dismiss;
    std::string character_context;
    std::string character_entry;
    std::string page_manager;
    std::string page_push;
    std::string page_push_reason;
};

ClientUiSymbols resolve_client_ui_symbols(fs::path metadata, const auto &bundle) {
    constexpr std::string_view symbol = "REDPOINT_RARE_GROWTH_MATERIAL_TUTORIAL";
    ClientUiSymbols result;
    for (const auto &[_, descriptor] : bundle.enums) {
        for (const auto &value : descriptor->value()) {
            if (value.name() == symbol && value.number() > 0)
                result.tutorial_id = value.number();
        }
    }
    if (fs::is_directory(metadata))
        metadata /= "dump.cs";
    std::ifstream input(metadata);
    std::set<std::tuple<std::string, std::string, std::string>> bag_accessors;
    std::string static_class;
    bool in_local_item = false;
    std::string current_namespace;
    std::set<std::string> bag_fields;
    const std::regex identifier("[A-Za-z_][A-Za-z0-9_]*");
    bool gameplay_page = false;
    bool sprite_proxy = false;
    bool wish_panel = false;
    bool wish_page = false;
    std::set<std::pair<std::string, std::string>> panel_roots, tab_grids;
    const std::regex wish_root(
        R"(public (UnityEngine\.Transform|MoleMole\.MonoGridScroller) (\w+) \{ get; \} // Get: (get_(panelTrans|tabGridScroller))\()");
    bool element_asset = false, element_style = false, avatar_slot = false;
    std::string provider;
    struct PrefabApi {
        std::set<std::string> load, destroy, dismiss;
    };
    std::map<std::string, PrefabApi> prefab_apis;

    const std::regex annotations(R"(\s*/\*[^*]*\*/|\[Optional\]\s*|\s*=\s*(true|false))");
    const std::regex prefab_load(
        R"(public static UnityEngine\.GameObject (\w+)\(System\.String \w+, ref System\.UInt32 \w+\))");
    const std::regex prefab_destroy(
        R"(public static System\.Void (\w+)\(System\.UInt32 \w+, UnityEngine\.GameObject \w+, System\.Boolean \w+, System\.Boolean \w+\))");
    const std::regex prefab_dismiss(
        R"(public static System\.Void (\w+)\(System\.UInt32 \w+, System\.Boolean \w+\))");
    std::set<std::string> element_types, slot_arrays, element_images;
    std::set<std::tuple<std::string, std::string, std::string>> style_getters;
    std::map<std::string, std::set<std::string>> panel_setters;

    const std::regex style_method(
        R"(public (static )?MoleMole\.ElementStyle\.Style (\w+)\(([\w.]+) \w+\s*(?:/\*[^*]*\*/)?\s*\))");
    const std::regex panel_method(R"(public System\.Void (\w+)\(([\w.]+) \w+\s*(?:/\*[^*]*\*/)?\s*\))");
    const std::regex slots_field(R"(public MoleMole\.MonoGachaPanel\.AvatarUP5Item\[\] (\w+);)");
    const std::regex style_field(R"(public MoleMole\.ElementStyle\.Style (\w+);)");
    const std::regex image_field(R"(public UnityEngine\.UI\.Image (\w+);)");
    std::set<std::string> wish_titles;
    const std::regex wish_title(
        R"(public System\.String (\w+) \{ get; set; \} // Get: get_TitleTextID\([^)]*\), Set: set_TitleTextID\()");
    std::set<std::string> loaders;
    const std::regex sprite_method(
        R"((?:public|protected) UnityEngine\.Sprite (\w+)\(System\.UInt64 \w+\s*(?:/\*[^*]*\*/)?\s*\))");
    bool stage_expansion = false;
    bool chat_displayer = false;
    bool option_row = false;
    std::set<std::string> minimap_properties;
    std::set<std::string> option_texts;
    const std::regex option_text(
        R"(public System\.String (\w+) \{ get; set; \} // Get: get_text\([^)]*\), Set: set_text\()");
    std::set<std::string> option_keys;
    std::set<std::string> option_buttons;
    std::set<std::tuple<std::string, std::string, std::string>> character_contexts;
    std::map<std::string, std::vector<std::tuple<std::string, std::string, std::string>>> page_routes;
    std::string sealed_class, sealed_base, entry_enum;
    bool has_character_view = false;
    std::set<std::string> character_entry_enums;
    const std::regex sealed(R"(^public sealed class (\w+) : (\w+(?:\.\w+)*) )");
    const std::regex character_ctor(R"(public (\w+)\(\[Optional\] (\w+) \w+ = \(\2\)0 )");
    const std::regex character_entry(R"(public const (\w+) MainToCharacter = )");
    const std::regex page_push(
        R"(public System\.Boolean (\w+)\((\w+) \w+ /\*[^*]*\*/, \[Optional\] System\.Boolean \w+ = true /\*[^*]*\*/, \[Optional\] (\w+) \w+ = \(\3\)0 )");
    const std::regex minimap_property(
        R"(public MoleMole\.MonoMiniMap (\w+) \{ get; \} // Get: get_miniMap\()");
    const std::regex gameplay_chrome(
        R"(public MoleMole\.(?:MonoBeyondExpansionInLevel|MonoMainPageChatDisplayer|MonoPrefabPlugin) (\w+) \{ get;[^}]*\} // Get: get_(beyondExpansionInLevel|activeChatDisplayer|chatDisplayer|prefabPlugin)\()");
    const std::regex page_controls(
        R"(public (?:UnityEngine\.UI\.(?:Button|Image)|MoleMole\.MonoInteePanel|MoleMole\.MonoActionPanelContainer) (\w+) \{ get;[^}]*\} // Get: get_(exitDungeonButton|inteePanel|actionPanelContainer|bagPageToggle|characterPageToggle|characterPageSprite)\()");
    const std::regex expansion_exit(
        R"(public UnityEngine\.Transform (\w+) \{ get;[^}]*\} // Get: get_(BtnExitTransform)\()");
    const std::regex chat_chrome(
        R"(public MoleMole\.(?:MonoNetworkVoiceSettingEntry|MonoUIContainer) (\w+) \{ get; \} // Get: get_(voiceEntry|btnVoice|btnMic|btnVoiceSettingPS)\()");
    const std::regex option_key(
        R"(public UnityEngine\.RectTransform (\w+) \{ get; \} // Get: get_keyContainer\()");
    const std::regex option_button(
        R"(public UnityEngine\.UI\.Button (\w+) \{ get; \} // Get: get_actionButton\()");
    auto finish_class = [&] {
        static_class.clear();
        in_local_item = false;
    };
    for (std::string line; std::getline(input, line);) {
        if (line.starts_with("public static class ")) {
            const auto start = std::string_view("public static class ").size();
            auto name = line.substr(start, line.find(' ', start) - start);
            if (std::regex_match(name, identifier))
                provider = current_namespace.empty() ? name : current_namespace + "." + name;
        }
        if (!provider.empty() &&
            (line.find("public static UnityEngine.GameObject ") != std::string::npos ||
             line.find("public static System.Void ") != std::string::npos) &&
            line.find("System.UInt32 ") != std::string::npos) {
            auto signature = std::regex_replace(line.substr(0, line.find('{')), annotations, "");
            std::smatch match;
            if (std::regex_search(signature, match, prefab_load))
                prefab_apis[provider].load.insert(match[1]);
            if (std::regex_search(signature, match, prefab_destroy))
                prefab_apis[provider].destroy.insert(match[1]);
            if (std::regex_search(signature, match, prefab_dismiss))
                prefab_apis[provider].dismiss.insert(match[1]);
        }
        if (current_namespace == "MoleMole") {
            if (line.starts_with("public class ElementStyle : UnityEngine.ScriptableObject"))
                element_asset = true;
            if (line.starts_with("public struct ElementStyle.Style ") ||
                line == "public struct ElementStyle.Style")
                element_style = true;
            if (line.starts_with("public struct MonoGachaPanel.AvatarUP5Item ") ||
                line == "public struct MonoGachaPanel.AvatarUP5Item")
                avatar_slot = true;
        }
        if ((element_asset || !provider.empty()) &&
            line.find("MoleMole.ElementStyle.Style ") != std::string::npos) {
            std::smatch match;
            if (element_asset && std::regex_search(line, match, style_field)) {
                result.element_asset_type = current_namespace + ".ElementStyle";
                if (!result.element_members.empty())
                    result.element_members.push_back(',');
                result.element_members += match[1].str();
            }
            if (std::regex_search(line, match, style_method)) {
                if (element_asset && !match[1].matched)
                    element_types.insert(match[3].str());
                if (!provider.empty() && match[1].matched)
                    style_getters.emplace(provider, match[2].str(), match[3].str());
            }
        }
        if (element_style) {
            if (line.find("public UnityEngine.Color color;") != std::string::npos)
                result.element_color = "color";
            if (line.find("public System.UInt64 gachaElementIconPathHash;") != std::string::npos)
                result.wish_icon_hash = "gachaElementIconPathHash";
        }
        if (avatar_slot) {
            std::smatch match;
            if (std::regex_search(line, match, image_field))
                element_images.insert(match[1].str());
        }
        if (line.starts_with("}")) {
            provider.clear();
            element_asset = element_style = avatar_slot = false;
        }
        if (line.starts_with("public class MonoSpriteProxy :"))
            sprite_proxy = true;
        if (current_namespace == "MoleMole" && line.starts_with("public class MonoInLevelGachaPage :"))
            wish_page = true;
        if (wish_page) {
            std::smatch match;
            if (std::regex_search(line, match, wish_root)) {
                if (match[1] == "UnityEngine.Transform" && match[4] == "panelTrans")
                    panel_roots.emplace(match[2].str(), match[3].str());
                if (match[1] == "MoleMole.MonoGridScroller" && match[4] == "tabGridScroller")
                    tab_grids.emplace(match[2].str(), match[3].str());
            }
            if (line.starts_with("}"))
                wish_page = false;
        }
        if (line.starts_with("public class MonoGachaPanel :"))
            wish_panel = true;
        if (wish_panel) {
            std::smatch match;
            if (std::regex_search(line, match, panel_method))
                panel_setters[match[2].str()].insert(match[1].str());
            if (std::regex_search(line, match, slots_field))
                slot_arrays.insert(match[1].str());
            if (std::regex_search(line, match, wish_title))
                wish_titles.insert(match[1].str());
            if (line.starts_with("}"))
                wish_panel = false;
        }
        if (sprite_proxy) {
            std::smatch match;
            if (std::regex_search(line, match, sprite_method))
                loaders.insert(match[1].str());
            if (line.starts_with("}"))
                sprite_proxy = false;
        }
        if (line.find(" MainToCharacter = ") != std::string::npos) {
            std::smatch match;
            if (std::regex_search(line, match, character_entry))
                character_entry_enums.insert(match[1]);
        }
        if (line.starts_with("public sealed class ")) {
            std::smatch match;
            if (std::regex_search(line, match, sealed)) {
                sealed_class = match[1];
                sealed_base = match[2];
            }
        }
        if (!sealed_class.empty()) {
            if (line.find("public MoleMole.MonoCharacterPage ") != std::string::npos)
                has_character_view = true;
            if (line.find("[Optional]") != std::string::npos) {
                std::smatch match;
                if (std::regex_search(line, match, character_ctor) && match[1] == sealed_class)
                    entry_enum = match[2];
                if (sealed_base == "MoleMole.GlobalManager" && std::regex_search(line, match, page_push))
                    page_routes[match[2]].emplace_back(sealed_class, match[1], match[3]);
            }
            if (line.starts_with("}")) {
                if (has_character_view && !entry_enum.empty())
                    character_contexts.emplace(sealed_class, sealed_base, entry_enum);
                sealed_class.clear();
                sealed_base.clear();
                entry_enum.clear();
                has_character_view = false;
            }
        }
        if (line.starts_with("public class MonoInLevelMainPage :"))
            gameplay_page = true;
        if (line.starts_with("public class MonoBeyondExpansionInLevel :"))
            stage_expansion = true;
        if (stage_expansion) {
            std::smatch match;
            if (std::regex_search(line, match, expansion_exit))
                result.stage_chrome_properties.emplace(match[2].str(), match[1].str());
            if (line.starts_with("}"))
                stage_expansion = false;
        }
        if (line.starts_with("public class MonoMainPageChatDisplayer :"))
            chat_displayer = true;
        if (line.starts_with("public class MonoPickupListItem :"))
            option_row = true;
        if (option_row) {
            std::smatch match;
            if (std::regex_search(line, match, option_text))
                option_texts.insert(match[1].str());
            if (std::regex_search(line, match, option_key))
                option_keys.insert(match[1].str());
            if (std::regex_search(line, match, option_button))
                option_buttons.insert(match[1].str());
            if (line.starts_with("}"))
                option_row = false;
        }
        if (gameplay_page) {
            std::smatch match;
            if (std::regex_search(line, match, minimap_property))
                minimap_properties.insert(match[1].str());
            if (std::regex_search(line, match, gameplay_chrome))
                result.stage_chrome_properties.emplace(match[2].str(), match[1].str());
            if (std::regex_search(line, match, page_controls))
                result.stage_chrome_properties.emplace(match[2].str(), match[1].str());
            if (line.starts_with("}"))
                gameplay_page = false;
        }
        if (chat_displayer) {
            std::smatch match;
            if (std::regex_search(line, match, chat_chrome))
                result.stage_chrome_properties.emplace(match[2].str(), match[1].str());
            if (line.starts_with("}"))
                chat_displayer = false;
        }

        constexpr std::string_view user_data_prefix = "public static MoleMole.UserLocalDataItem ";
        if (line.starts_with("// Namespace:")) {
            current_namespace = line.substr(13);
            current_namespace.erase(0, current_namespace.find_first_not_of(" \t"));
            if (auto pos = current_namespace.find_first_of(" \r\t"); pos != std::string::npos)
                current_namespace.resize(pos);
        } else if (line.starts_with("}")) {
            finish_class();
        } else if (line.starts_with("public class UserLocalDataItem ") && current_namespace == "MoleMole") {
            in_local_item = true;
        } else if (current_namespace.empty() && line.starts_with("public ") &&
                   line.find(" class ") != std::string::npos && !line.starts_with("\t")) {
            const auto start = line.find(" class ") + 7;
            static_class = line.substr(start, line.find(' ', start) - start);
        } else if (!static_class.empty() && line.find(user_data_prefix) != std::string::npos) {
            const auto start = line.find(user_data_prefix) + user_data_prefix.size();
            const auto end = line.find(" { get; }", start);
            if (end != std::string::npos && std::regex_match(static_class, identifier)) {
                auto prop = line.substr(start, end - start);
                auto getter = line.find("// Get: ", end);
                std::string method;
                if (getter != std::string::npos) {
                    getter += 8;
                    method = line.substr(getter, line.find("(", getter) - getter);
                    if (!std::regex_match(method, identifier))
                        method.clear();
                }
                if (std::regex_match(prop, identifier))
                    bag_accessors.emplace(static_class, prop, method);
            }
        } else if (in_local_item && (line.find("public System.Collections.Generic.HashSet<System.UInt64> ") !=
                                         std::string::npos ||
                                     line.find("public System.Collections.Generic.List<System.UInt64> ") !=
                                         std::string::npos)) {
            const auto end = line.find(';');
            const auto start = line.rfind(' ', end);
            if (start == std::string::npos || end == std::string::npos)
                continue;
            auto field = line.substr(start + 1, end - start - 1);
            if (!std::regex_match(field, identifier))
                continue;
            if (astralia::mizuki::bag_badge_field(field))
                bag_fields.insert(field);
        } else if (const auto pos = line.find(" REDPOINT_RARE_GROWTH_MATERIAL_TUTORIAL = ");
                   pos != std::string::npos && line.find("public const ") != std::string::npos) {
            const auto start = line.find(" = ", pos) + 3;
            const auto end = line.find(';', start);
            unsigned id = 0;
            if (end != std::string::npos) {
                const auto [stop, error] = std::from_chars(line.data() + start, line.data() + end, id);
                if (error == std::errc{} && stop == line.data() + end)
                    result.tutorial_id = id;
            }
        }
    }
    finish_class();
    if (minimap_properties.size() == 1)
        result.minimap_property = *minimap_properties.begin();
    if (option_texts.size() == 1)
        result.option_text = *option_texts.begin();
    if (option_keys.size() == 1)
        result.option_key_container = *option_keys.begin();
    if (loaders.size() == 1)
        result.sprite_by_hash = *loaders.begin();
    if (element_types.size() == 1) {
        result.element_enum = *element_types.begin();
        const auto &setters = panel_setters[result.element_enum];
        if (setters.size() == 1)
            result.panel_element_setter = *setters.begin();
        std::erase_if(style_getters,
                      [&](const auto &item) { return std::get<2>(item) != result.element_enum; });
        if (style_getters.size() == 1) {
            result.element_owner = std::get<0>(*style_getters.begin());
            result.element_getter = std::get<1>(*style_getters.begin());
        }
    }
    std::erase_if(prefab_apis, [](const auto &pair) {
        const auto &api = pair.second;
        return api.load.empty() || api.destroy.empty() || api.dismiss.empty();
    });
    if (prefab_apis.size() == 1) {
        const auto &[path, api] = *prefab_apis.begin();
        if (api.load.size() == 1 && api.destroy.size() == 1 && api.dismiss.size() == 1) {
            result.prefab_owner = path;
            result.prefab_load = *api.load.begin();
            result.prefab_destroy = *api.destroy.begin();
            result.prefab_dismiss = *api.dismiss.begin();
        }
    }
    if (slot_arrays.size() == 1)
        result.wish_slots = *slot_arrays.begin();
    if (element_images.size() == 1)
        result.wish_element_image = *element_images.begin();
    if (wish_titles.size() == 1)
        result.wish_title_property = *wish_titles.begin();
    if (panel_roots.size() == 1)
        std::tie(result.wish_panel_root, result.wish_panel_getter) = *panel_roots.begin();
    if (tab_grids.size() == 1)
        std::tie(result.wish_tab_grid, result.wish_grid_getter) = *tab_grids.begin();
    if (option_buttons.size() == 1)
        result.option_action_button = *option_buttons.begin();
    std::erase_if(character_contexts,
                  [&](const auto &context) { return !character_entry_enums.contains(std::get<2>(context)); });
    if (character_contexts.size() == 1) {
        const auto &[context, base, entry] = *character_contexts.begin();
        if (const auto route = page_routes.find(base);
            route != page_routes.end() && route->second.size() == 1) {
            result.character_context = context;
            result.character_entry = entry;
            std::tie(result.page_manager, result.page_push, result.page_push_reason) = route->second.front();
        }
    }
    for (const auto &[type, prop, getter] : bag_accessors)
        result.bag_accessors += "{'" + type + "','" + prop + "','" + getter + "'},";
    for (const auto &name : bag_fields)
        result.bag_new_fields += "'" + name + "',";
    return result;
}

inline Json resolve_symbols_from_dump_cs(const fs::path &dump_cs_path, const std::string &build) {
    std::ifstream in(dump_cs_path);
    if (!in)
        throw std::runtime_error("");
    std::vector<char> io_buf(1024 * 1024);
    in.rdbuf()->pubsetbuf(io_buf.data(), static_cast<std::streamsize>(io_buf.size()));

    std::string type_enum;
    std::string security_enum;
    {
        std::string line;
        std::string cur_enum;
        std::set<std::string> members;
        auto flush_enum = [&]() {
            if (cur_enum.empty())
                return;
            if (members.contains("MONSTER_NONE") && members.contains("MONSTER_ORDINARY") &&
                members.contains("MONSTER_BOSS")) {
                type_enum = cur_enum;
            }
            if (members.size() == 3 && members.contains("NORMAL") && members.contains("ELITE") &&
                members.contains("BOSS")) {
                security_enum = cur_enum;
            }
            cur_enum.clear();
            members.clear();
        };
        while (std::getline(in, line)) {
            if (line.starts_with("public enum ")) {
                flush_enum();
                const auto sp = line.find(' ', 12);
                if (sp != std::string::npos) {
                    cur_enum = line.substr(12, sp - 12);
                }
            } else if (!cur_enum.empty()) {
                if (line.starts_with("}")) {
                    flush_enum();
                } else {
                    const auto pos = line.find("public const " + cur_enum + " ");
                    if (pos != std::string::npos) {
                        const auto start = pos + 13 + cur_enum.size() + 1;
                        const auto eq = line.find(" =", start);
                        if (eq != std::string::npos) {
                            members.insert(line.substr(start, eq - start));
                        }
                    }
                }
            }
        }
        flush_enum();
    }

    std::string monster_row;
    std::string monster_type_field;
    std::string monster_sec_field;
    std::string monster_holder;
    std::string monster_lookup;

    if (!type_enum.empty() && !security_enum.empty()) {
        in.clear();
        in.seekg(0);
        std::string line;
        std::string cur_class;
        std::string found_tfield, found_sfield;
        auto flush_class = [&]() {
            if (!cur_class.empty() && !found_tfield.empty() && !found_sfield.empty()) {
                monster_row = cur_class;
                monster_type_field = found_tfield;
                monster_sec_field = found_sfield;
            }
            cur_class.clear();
            found_tfield.clear();
            found_sfield.clear();
        };
        const std::string t_needle = " " + type_enum + " ";
        const std::string s_needle = " " + security_enum + " ";
        while (std::getline(in, line)) {
            if (line.starts_with("public class ")) {
                flush_class();
                const auto sp = line.find(' ', 13);
                if (sp != std::string::npos) {
                    cur_class = line.substr(13, sp - 13);
                }
            } else if (!cur_class.empty()) {
                if (line.starts_with("}")) {
                    flush_class();
                    if (!monster_row.empty())
                        break;
                } else if (line.find(';') != std::string::npos && line.find('(') == std::string::npos) {
                    auto extract_field = [&](const std::string &needle) -> std::string {
                        const auto p = line.find(needle);
                        if (p == std::string::npos)
                            return {};
                        const auto start = p + needle.size();
                        const auto semi = line.find(';', start);
                        if (semi == std::string::npos)
                            return {};
                        return trim_ascii(line.substr(start, semi - start));
                    };
                    if (found_tfield.empty())
                        found_tfield = extract_field(t_needle);
                    if (found_sfield.empty())
                        found_sfield = extract_field(s_needle);
                }
            }
        }
        flush_class();
    }

    if (!monster_row.empty()) {
        in.clear();
        in.seekg(0);
        std::string line;
        std::string cur_static;
        bool has_dict = false;
        std::string lookup_name;
        const std::string dict_needle = "Dictionary<System.UInt32, " + monster_row + ">";
        const std::string meth_needle = "public static " + monster_row + " ";
        auto flush_static = [&]() {
            if (!cur_static.empty() && has_dict && !lookup_name.empty()) {
                monster_holder = cur_static;
                monster_lookup = lookup_name;
            }
            cur_static.clear();
            has_dict = false;
            lookup_name.clear();
        };
        while (std::getline(in, line)) {
            if (line.starts_with("public static class ")) {
                flush_static();
                const auto sp = line.find(' ', 20);
                if (sp != std::string::npos) {
                    cur_static = line.substr(20, sp - 20);
                }
            } else if (!cur_static.empty()) {
                if (line.starts_with("}")) {
                    flush_static();
                    if (!monster_holder.empty())
                        break;
                } else {
                    if (line.find(dict_needle) != std::string::npos)
                        has_dict = true;
                    const auto mp = line.find(meth_needle);
                    if (lookup_name.empty() && mp != std::string::npos &&
                        line.find("(System.UInt32 ", mp) != std::string::npos) {
                        const auto start = mp + meth_needle.size();
                        const auto lp = line.find('(', start);
                        const auto rp = (lp != std::string::npos) ? line.find(')', lp) : std::string::npos;
                        if (lp != std::string::npos && rp != std::string::npos) {

                            std::string sig = line.substr(lp + 1, rp - lp - 1);
                            while (true) {
                                const auto cs = sig.find("/*");
                                if (cs == std::string::npos)
                                    break;
                                const auto ce = sig.find("*/", cs + 2);
                                if (ce == std::string::npos)
                                    break;
                                sig.erase(cs, ce - cs + 2);
                            }
                            if (sig.find(',') == std::string::npos) {
                                lookup_name = line.substr(start, lp - start);
                            }
                        }
                    }
                }
            }
        }
        flush_static();
    }

    Json out{
        {"schema", "astralia.client-symbols/1"},
        {"client_build", build},
        {"source", "dump.cs"},
    };
    if (!monster_holder.empty() && !monster_row.empty() && !monster_lookup.empty()) {
        out["monster_excel"] = {
            {"holder_class", monster_holder},      {"row_class", monster_row},
            {"lookup_method", monster_lookup},     {"type_enum", type_enum},
            {"security_enum", security_enum},      {"type_field", monster_type_field},
            {"security_field", monster_sec_field},
        };
    }
    return out;
}
}
namespace astralia::mizuki::profile {
inline unsigned animator_integer_type(const fs::path &metadata) {
    unsigned integer_type = 0;
    if (!metadata.empty()) {
        std::ifstream in(metadata);
        bool inside = false;
        const std::regex member(R"(\bAnimatorControllerParameterType\s+Int\s*=\s*([0-9]+))");
        for (std::string line; std::getline(in, line);) {
            if (!inside) {
                inside = line.find("enum AnimatorControllerParameterType ") != std::string::npos;
                continue;
            }
            if (line.starts_with('}'))
                break;
            std::smatch match;
            if (std::regex_search(line, match, member)) {
                integer_type = static_cast<unsigned>(std::stoul(match[1].str()));
                break;
            }
        }
    }
    return integer_type;
}
}
#ifdef ASTRALIA_WARDROBE
#include <capstone/capstone.h>
#include <algorithm>
#include <cstring>
#include <iostream>
namespace astralia::mizuki::profile {

Json resolve_native_wardrobe(const fs::path &executable, const fs::path &metadata, const auto &bundle,
                             auto &&load_image) {
    const auto require = [](bool ok) {
        if (!ok)
            throw std::runtime_error("");
    };
    const auto init = bundle.packet_by_deobf.find("BydCostumeLocalSetInfoInitializedNotify");
    const auto deletion = bundle.packet_by_deobf.find("BeyondDelCostumeSetRsp");
    if (init == bundle.packet_by_deobf.end() || deletion == bundle.packet_by_deobf.end())
        return Json::object();
    if (executable.empty() || metadata.empty()) {

        return Json::object();
    }
    auto argument = [&](std::size_t packet) { return "(" + bundle.packets.at(packet).raw_name + " "; };
    const auto init_argument = argument(init->second);
    const auto delete_argument = argument(deletion->second);
    std::set<std::uint32_t> init_handlers, delete_handlers;
    std::ifstream dump(metadata);
    std::string line;
    std::string current_type, handler_type;
    std::map<std::string, std::map<std::string, unsigned>> operations;
    std::map<std::string, std::set<std::uint32_t>> operation_encoders, operation_decoders;
    const std::map<std::string, std::string> operation_names{
        {"Save", "save"},
        {"Add", "add"},
        {"Change", "change"},
        {"PreImport", "pre_import"},
        {"Import", "import"},
        {"SaveTrial", "save_trial"},
        {"ChangeToTrial", "change_to_trial"},
        {"ChangeToNormal", "change_to_normal"},
    };
    const std::regex encoder(R"(^\s*public [\w.]+\(([\w.]+) \w+ )");
    const std::regex operation_decoder(R"(^\s*public static ([\w.]+) \w+\(System\.UInt32 )");
    std::map<std::string, std::string> operation_markers;
    for (const auto &[name, key] : operation_names)
        operation_markers.emplace(name, " " + name + " = ");
    std::uint32_t previous_rva = 0;
    while (std::getline(dump, line)) {
        for (const auto prefix : {"public sealed class ", "public class ", "public enum "}) {
            if (line.starts_with(prefix)) {
                const auto start = std::strlen(prefix);
                current_type = line.substr(start, line.find(' ', start) - start);
                break;
            }
        }
        if (line.find("private System.Void ") != std::string::npos && previous_rva != 0) {
            if (line.find(init_argument) != std::string::npos) {
                init_handlers.insert(previous_rva);
                handler_type = current_type;
            }
            if (line.find(delete_argument) != std::string::npos)
                delete_handlers.insert(previous_rva);
        }
        if (previous_rva != 0 && line.starts_with("\tpublic ")) {
            std::smatch match;

            constexpr auto anchored = std::regex_constants::match_continuous;

            const auto separator = line.find_first_of(" (", std::string_view("\tpublic ").size());
            if (separator != std::string::npos && line[separator] == '(' &&
                std::regex_search(line, match, encoder, anchored))
                operation_encoders[match[1].str()].insert(previous_rva);
            if (line.starts_with("\tpublic static ") && line.find("(System.UInt32 ") != std::string::npos &&
                std::regex_search(line, match, operation_decoder, anchored))
                operation_decoders[match[1].str()].insert(previous_rva);
        }
        if (line.find("public const ") != std::string::npos)
            for (const auto &[name, text] : operation_markers) {
                const auto marker = line.find(text);
                if (marker == std::string::npos ||
                    line.find("public const " + current_type + " ") == std::string::npos)
                    continue;
                unsigned number;
                const auto *start = line.data() + marker + name.size() + 4;
                if (std::from_chars(start, line.data() + line.size(), number).ec == std::errc{}) {
                    operations[current_type].emplace(name, number);
                }
            }
        previous_rva = 0;
        const auto marker = line.find("// RVA: 0x");
        if (marker != std::string::npos) {
            const auto *start = line.data() + marker + std::string_view("// RVA: 0x").size();
            std::from_chars(start, line.data() + line.size(), previous_rva, 16);
        }
    }
    require(init_handlers.size() == 1 && delete_handlers.size() == 1);
    const auto &image = load_image();
    auto mapped_u32 = [&](std::size_t offset) {
        require(offset <= image.mapped.size() && image.mapped.size() - offset >= 4);
        std::uint32_t number;
        std::memcpy(&number, image.mapped.data() + offset, sizeof(number));
        return number;
    };
    const auto optional_header = image.le(0x3c, 4) + 24;
    constexpr unsigned exception_directory = 3;
    const auto directory = optional_header + 112 + exception_directory * 8;
    const auto entries = image.le(directory, 4);
    const auto directory_size = image.le(directory + 4, 4);
    struct Decoder {
        csh handle = 0;
        ~Decoder() {
            if (handle != 0)
                cs_close(&handle);
        }
    } decoder;
    require(cs_open(CS_ARCH_X86, CS_MODE_64, &decoder.handle) == CS_ERR_OK &&
                cs_option(decoder.handle, CS_OPT_DETAIL, CS_OPT_ON) == CS_ERR_OK);
    auto disassemble = [&](std::uint32_t rva, auto inspect) {
        constexpr unsigned runtime_function_size = 12;
        for (std::uint64_t offset = 0; offset + runtime_function_size <= directory_size;
             offset += runtime_function_size) {
            if (mapped_u32(entries + offset) != rva)
                continue;
            const auto end = mapped_u32(entries + offset + 4);
            require(end > rva && end <= image.mapped.size());
            cs_insn *instructions = nullptr;
            const auto count =
                cs_disasm(decoder.handle, image.mapped.data() + rva, end - rva, rva, 0, &instructions);
            const auto values = inspect(instructions, count);
            cs_free(instructions, count);
            return values;
        }
        throw std::runtime_error("");
    };
    auto comparisons = [&](std::uint32_t rva) {
        return disassemble(rva, [](const cs_insn *instructions, std::size_t count) {
            std::set<unsigned> values;
            for (std::size_t i = 0; i + 1 < count; ++i) {
                if (instructions[i].id != X86_INS_CMP ||
                    (instructions[i + 1].id != X86_INS_JE && instructions[i + 1].id != X86_INS_JNE))
                    continue;
                const auto &args = instructions[i].detail->x86;
                if (args.op_count == 2 && args.operands[0].type == X86_OP_REG && args.operands[0].size == 4 &&
                    args.operands[1].type == X86_OP_IMM && args.operands[1].imm > 0 &&
                    args.operands[1].imm <= UINT32_MAX) {
                    values.insert(static_cast<unsigned>(args.operands[1].imm));
                }
            }
            return values;
        });
    };
    const auto init_values = comparisons(*init_handlers.begin());
    const auto delete_values = comparisons(*delete_handlers.begin());
    std::vector<unsigned> shared;
    std::set_intersection(init_values.begin(), init_values.end(), delete_values.begin(), delete_values.end(),
                          std::back_inserter(shared));
    require(shared.size() == 1);
    std::string operation_type;
    for (const auto &[type, values] : operations) {
        if (!type.starts_with(handler_type + ".") || values.size() != operation_names.size())
            continue;
        require(operation_type.empty());
        operation_type = type;
    }
    require(!operation_type.empty());
    auto operation_shifts = [&](const std::set<std::uint32_t> &methods, unsigned opcode) {
        std::set<unsigned> shifts;
        for (const auto rva : methods) {
            const auto values = disassemble(rva, [opcode](const cs_insn *instructions, std::size_t count) {
                std::set<unsigned> values;
                for (std::size_t i = 0; i < count; ++i) {
                    if (instructions[i].id != opcode)
                        continue;
                    const auto &args = instructions[i].detail->x86;
                    if (args.op_count == 2 && args.operands[0].type == X86_OP_REG &&
                        args.operands[0].size == 4 && args.operands[1].type == X86_OP_IMM &&
                        args.operands[1].imm > 0 && args.operands[1].imm < 32) {
                        values.insert(static_cast<unsigned>(args.operands[1].imm));
                    }
                }
                return values;
            });
            shifts.insert(values.begin(), values.end());
        }
        return shifts;
    };
    const auto encode_shifts = operation_shifts(operation_encoders[operation_type], X86_INS_SHL);
    const auto decode_shifts = operation_shifts(operation_decoders[operation_type], X86_INS_SHR);
    require(encode_shifts.size() == 1 && encode_shifts == decode_shifts);
    const auto shift = *decode_shifts.begin();
    Json contract = {{"operation_shift", shift}};
    for (const auto &[name, key] : operation_names) {
        const auto value = operations.at(operation_type).at(name);
        require(value <= (UINT32_MAX >> shift));
        contract[key] = value;
    }
    return {{"active_wardrobe_slot", shared.front()}, {"wardrobe_operations", contract}};
}
Json resolve_native_wardrobe(const fs::path &executable, const fs::path &metadata, const auto &bundle) {
    return resolve_native_wardrobe(executable, metadata, bundle,
                                   [&] { return mizuki_analysis::PeImage(executable.string()); });
}
}
#endif

#endif

#pragma endregion

#pragma region quest_effects.hpp
#pragma once

#include <nlohmann/json.hpp>
#include <algorithm>
#include <charconv>
#include <map>
#include <limits>
#include <set>
#include <sstream>
#include <stdexcept>

namespace astralia::update {

inline unsigned history_child_radix(const std::map<unsigned, unsigned>& links) {
    uint64_t low = 2, high = std::numeric_limits<unsigned>::max();
    for (const auto& [sub, parent] : links) {
        if (!parent) throw std::runtime_error("");
        low = std::max(low, sub / (uint64_t(parent) + 1) + 1);
        high = std::min(high, uint64_t(sub / parent));
        if (low > high)
            throw std::runtime_error("");
    }
    if (low != high) throw std::runtime_error("");
    return static_cast<unsigned>(low);
}

struct QuestWorldEffects {
    using Row = nlohmann::json;
    using Key = std::pair<unsigned, unsigned>;
    std::set<Key> points, regions, unhidden;
    std::map<unsigned, std::set<unsigned>> successors;
    using Writes = std::map<unsigned, std::pair<unsigned, bool>>;
    std::map<unsigned, Writes> area_writes;
    std::map<Key, Writes> tag_writes;
    std::map<Key, std::set<unsigned>> tag_producers;
    Row concurrent_changes = Row::array();
    Row diagnostics = Row::array();

    static unsigned number(std::string_view token) {
        unsigned value = 0;
        const auto result = std::from_chars(token.begin(), token.end(), value);
        if (result.ec != std::errc{} || result.ptr != token.end())
            throw std::invalid_argument("");
        return value;
    }

    static std::string argument(const Row& value) {
        return value.is_string() ? value.get<std::string>() : value.dump();
    }

    bool collect(unsigned parent, const Row& sub, const Row& action) {
        const auto kind = action.value("type", "");
        const bool area = kind == "QUEST_EXEC_UNLOCK_AREA";
        const bool point = kind == "QUEST_EXEC_UNLOCK_POINT" || kind == "QUEST_EXEC_UNHIDE_SCENE_POINT"
            || kind == "QUEST_EXEC_UNHIDE_POINT";
        const bool batch = kind == "QUEST_EXEC_BATCH_CHANGE_MAP_AREA";
        const bool tag = kind == "QUEST_EXEC_ADD_SCENE_TAG" || kind == "QUEST_EXEC_DEL_SCENE_TAG";
        if (!area && !point && !tag && !batch && kind != "QUEST_EXEC_CHANGE_MAP_AREA_STATE") return false;
        try {
            const auto& args = action.at("param");
            const unsigned order = sub.value("order", 0u);
            if (area || point || tag) {
                const unsigned scene = number(argument(args.at(0)));
                std::istringstream list(argument(args.at(1)));
                std::string id;
                while (std::getline(list, id, ',')) {
                    const Key target{scene, number(id)};
                    if (tag) {
                        auto& write = tag_writes[target][parent];
                        if (kind == "QUEST_EXEC_ADD_SCENE_TAG") tag_producers[target].insert(parent);
                        if (order >= write.first) write = {order, kind == "QUEST_EXEC_ADD_SCENE_TAG"};
                    } else if (area) regions.insert(target);
                    else {
                        points.insert(target);
                        if (kind != "QUEST_EXEC_UNLOCK_POINT") unhidden.insert(target);
                    }
                }
            } else {
                std::istringstream changes(batch ? argument(args.at(0))
                    : argument(args.at(0)) + "," + argument(args.at(1)));
                std::string entry;
                while (std::getline(changes, entry, ';')) {
                    const auto split = entry.find(',');
                    if (split == std::string::npos) throw std::invalid_argument("");
                    const unsigned id = number(entry.substr(0, split));
                    const unsigned flag = number(entry.substr(split + 1));
                    if (flag > 1) throw std::invalid_argument("");
                    auto& write = area_writes[id][parent];
                    if (order >= write.first) write = {order, flag != 0};
                }
            }
        } catch (const std::exception& ex) {
            throw std::runtime_error("");
        }
        return true;
    }

    bool precedes(unsigned from, unsigned to) const {
        std::set<unsigned> visited{from};
        std::vector<unsigned> pending{from};
        while (!pending.empty()) {
            const unsigned current = pending.back();
            pending.pop_back();
            const auto links = successors.find(current);
            if (links == successors.end()) continue;
            for (const auto candidate : links->second) {
                if (candidate == to) return true;
                if (visited.insert(candidate).second) pending.push_back(candidate);
            }
        }
        return false;
    }

    void connect_tags() {
        std::set<Key> inferred;
        for (const auto& [key, producers] : tag_producers) {
            if (producers.size() != 1) continue;
            const unsigned producer = *producers.begin();
            const auto& writes = tag_writes.at(key);
            if (!writes.at(producer).second) continue;
            for (const auto& [parent, write] : writes) {

                if (!write.second && !precedes(parent,producer)) inferred.emplace(producer, parent);
            }
        }
        for (const auto& [from,to] : inferred)
            if (!inferred.contains({to,from})) successors[from].insert(to);
    }

    template<class Target>
    std::map<Target, bool> final_states(const std::map<Target, Writes>& entries) {
        std::map<Target, bool> states;
        for (const auto& [area, writes] : entries) {
            std::set<bool> terminal;
            for (const auto& [parent, write] : writes) {
                const bool superseded = std::ranges::any_of(writes, [&](const auto& candidate) {
                    return candidate.first != parent && precedes(parent,candidate.first);
                });
                if (!superseded) terminal.insert(write.second);
            }
            if (terminal.empty()) {
                diagnostics.push_back({{"target", area}, {"reason", "cyclic_world_changes"}, {"writes", writes}});
                continue;
            }

            if (terminal.size() > 1) concurrent_changes.push_back({
                {"target", area}, {"policy","completed_removal"}, {"writes",writes}});
            states[area] = !terminal.contains(false);
        }
        return states;
    }
};

inline std::set<unsigned> archive_keys(const nlohmann::json& rows, std::string metadata_key) {
    if (rows.empty()) return {};
    if (rows.front().contains("id")) metadata_key = "id";
    std::map<std::string, std::set<unsigned>> columns;
    for (const auto& row : rows) {
        for (const auto& [key, value] : row.items()) {
            if (value.is_number_unsigned() && value > 0 && value <= UINT32_MAX)
                columns[key].insert(value.get<unsigned>());
        }
    }
    std::vector<std::string> matches;
    for (const auto& [name, values] : columns) {
        if (values.size() != rows.size()) continue;
        if (!metadata_key.empty()) {
            if (name == metadata_key) return values;
            continue;
        }
        for (const auto& [reference, ids] : columns) {
            if (reference == name || ids.empty() || ids.size() >= values.size()) continue;
            if (std::ranges::all_of(ids, [&](unsigned id) { return values.contains(id); })) {
                matches.push_back(name);
                break;
            }
        }
    }
    if (matches.size() != 1)
        throw std::runtime_error("");
    return columns.at(matches.front());
}
}

#pragma endregion

#pragma region resources.hpp
#pragma once

#include "contract.hpp"
#include "gadget_inputs.hpp"
#include "resources/catalog.hpp"
#include "quest_effects.hpp"
#include "update.hpp"

#include <future>
#include <memory>
#include <string>
#include <vector>

namespace astralia::update {

Json compile_encounter_resources(const std::string& build, const fs::path& resources_root,
                                 const fs::path& output, const fs::path& workspace, const fs::path& metadata);

struct ResourceInputs {
    explicit ResourceInputs(const fs::path& root);
    GadgetInputs gadgets;
    std::shared_future<Json> materials;
    std::shared_future<catalog::RewardTables> rewards;
    std::unique_ptr<catalog::TextMaps> texts;
    std::future<catalog::EncounterFiles> encounters;
    std::vector<std::future<void>> release_catalog_inputs();
};

struct ProfilePlacements {
    Json rows;
    Json flowers;
    Json presentation;
    std::string boss_rewards = "{}";
    std::size_t boss_reward_previews = 0;
    std::size_t dynamic_gather = 0, gather_refresh = 0, damageable_gadgets = 0;
    std::size_t native_breakable_gadgets = 0, monster_routes = 0, cooking_fire_types = 0;
    bool dynamic_world_levels = false, field_drops = false, has_presentation = false;

    void write(const fs::path& source, const fs::path& output, bool resources) const;
};

bool compile_field_drops(const fs::path& workspace, const fs::path& resources_root, const fs::path& excel,
                         const DeobfBundle& bundle, ProfilePlacements& output, const ResourceInputs& inputs);

ProfilePlacements compile_placements(const fs::path& workspace, const fs::path& placement_source,
                                     const fs::path& resources_root, const fs::path& metadata_path,
                                     const DeobfBundle& bundle, const Json& canonical,
                                     const ResourceInputs* inputs);

struct ProfileCatalogs {
    Json summary = Json::object();
    QuestWorldEffects quests;
};

ProfileCatalogs compile_base_catalogs(const fs::path& workspace, const fs::path& resources_root,
                                      const DeobfBundle& bundle, const std::string& build,
                                      const fs::path& out_resources_dir,
                                      const fs::path& combat_defaults, const fs::path& metadata,
                                      ResourceInputs& inputs, const Json& excel_tables);

Json compile_profile_resources(const fs::path& workspace,
                               const fs::path& resources_root,
                               const DeobfBundle& bundle,
                               const std::string& build, std::future<ProfileCatalogs> base_catalogs,
                               const fs::path& out_resources_dir,
                               unsigned rare_growth_red_point_id,
                               bool scene_creator_uid_verified,
                               const Json& excel_tables, const Json& native_wardrobe,
                               const ProfilePlacements& placement_data, const ResourceInputs& inputs, const fs::path& previous);

}

#pragma endregion

#pragma region reward_json.hpp
#pragma once

#include "update.hpp"
#include <string_view>

namespace astralia::update::reward_json {

using Fields = std::map<std::string, std::string>;

inline std::string object(const Fields& encoded) {
    std::string result = "{";
    for (const auto& [key, value] : encoded) {
        if (result.size() > 1) result += ',';
        result += Json(key).dump();
        result += ':';
        result += value;
    }
    result += '}';
    return result;
}

inline std::string with_member(const Json& source, const std::string& member, std::string encoded) {
    Fields fields;
    for (const auto& [key, value] : source.items())
        if (key != member) fields.emplace(key, value.dump());
    fields.emplace(member, std::move(encoded));
    return object(fields);
}

}

#pragma endregion

#pragma region stygian_arenas.hpp
#pragma once

#include <filesystem>
#include <map>
#include <nlohmann/json.hpp>
#include <set>
#include <stdexcept>
#include <vector>

namespace astralia::update {

template<class Reader>
nlohmann::json stygian_arenas(const std::filesystem::path& workspace,
                               const std::filesystem::path& excel,
                               const nlohmann::json& schedule, Reader read) {
    using Json = nlohmann::json;

    std::map<unsigned, unsigned> dungeon_scenes, playable;
    for (const Json& row : read(excel / "DungeonExcelConfigData.json"))
        if (row.value("type", "") == "DUNGEON_LEY_LINE_CHALLENGE")
            dungeon_scenes.emplace(row.at("id").get<unsigned>(), row.at("sceneId").get<unsigned>());
    for (const Json& row : read(excel / "LeyLineDifficultyExcelConfigData.json")) {
        const unsigned id = row.value("leyLineDungeonId", 0u);
        if (!id) continue;
        if (!dungeon_scenes.contains(id) || (playable.contains(dungeon_scenes.at(id)) && playable.at(dungeon_scenes.at(id)) != id))
            throw std::runtime_error("");
        playable[dungeon_scenes.at(id)] = id;
    }
    std::map<unsigned, Json> arena_configs;
    for (const Json& row : read(excel / "LeyLineDungeonExcelConfigData.json"))
        arena_configs.emplace(row.at("id").get<unsigned>(), row);
    Json arenas = Json::array(), scenes = Json::array();
    for (unsigned config : schedule.at("dungeonConfigIdList").get<std::vector<unsigned>>()) {
        if (!arena_configs.contains(config)) throw std::runtime_error("");
        const auto& row = arena_configs.at(config);
        const unsigned base = row.at("dungeonId").get<unsigned>();
        const unsigned scene = dungeon_scenes.contains(base) ? dungeon_scenes.at(base) : 0;
        const unsigned prepare = row.value("prepareGalleryId", 0u), battle = row.value("battleGalleryId", 0u);
        if (!scene || !prepare || !battle || prepare == battle)
            throw std::runtime_error("");
        scenes.push_back(scene);
        arenas.push_back({{"scene",scene},{"dungeon",playable.contains(scene) ? playable.at(scene) : base},
                          {"preparation_gallery",prepare},{"battle_gallery",battle}});
    }

    const Json contract = read(workspace / "update/canonical-contract.json");
    const auto& options = contract.at("enums").at("PlayerDieOption").at("values");
    if (arenas.empty()) throw std::runtime_error("");
    return {{"scenes",scenes}, {"arenas",arenas},
            {"replay_option",options.at("DieOptReplay")}, {"cancel_option",options.at("DieOptCancel")}};
}
}

#pragma endregion

#pragma region stygian_health.hpp
#pragma once
#include <nlohmann/json.hpp>
#include <limits>
#include <filesystem>
#include <map>
#include <vector>
#include <set>
#include <stdexcept>
#include <string>
#include <string_view>

namespace astralia::update {

template<class Reader, class TextReader>
inline nlohmann::json monster_titles(const std::filesystem::path& excel, Reader read, TextReader read_text) {
    namespace fs=std::filesystem;
    const auto data_dir=excel.parent_path();
    std::map<std::string, std::vector<unsigned>> title_hashes;
    if (!fs::is_regular_file(excel / "MonsterTitleExcelConfigData.json"))
        throw std::runtime_error("");
    for (const auto& row : read(excel / "MonsterTitleExcelConfigData.json")) {
        if (!row.is_object()) continue;
        const unsigned id = row.value("titleID", 0u);
        const auto hash = row.value("titleNameTextMapHash", 0ull);
        if (id && hash) title_hashes[std::to_string(hash)].push_back(id);
    }
    auto titles = nlohmann::json::object();
    for (const auto* lang : {"JP", "EN", "CHS"}) {
        for (const auto& dir : {data_dir.parent_path() / "TextMap", data_dir / "TextMap"}) {
            for (const auto* base : {"TextMap", "TextMap_Medium"}) {
                auto path = dir / (std::string(base) + lang + ".json");
                if (!fs::is_regular_file(path)) continue;
                const auto& map = read_text(path);
                for (const auto& [hash, ids] : title_hashes) {
                    std::string_view text;
                    if constexpr (requires { map.label(hash); }) {
                        text = map.label(hash).value_or(std::string_view{});
                    } else {
                        const auto it = map.find(hash);
                        if (it != map.end() && it->is_string()) text = it->template get_ref<const std::string&>();
                    }
                    if (!text.empty()) for (auto id : ids) titles.emplace(std::to_string(id), std::string(text));
                }
            }
        }
        if (!titles.empty()) break;
    }
    return titles;
}

inline nlohmann::json stygian_health(const nlohmann::json& policy,
                                    const nlohmann::json& season) {
    auto hp = policy.at("high_hp");
    const auto& grid = season.at("monsters");
    if (!grid.is_array() || grid.empty())
        throw std::runtime_error("");
    const auto& roster = grid.back();
    if (!hp.is_array() || hp.size() != 2
        || !roster.is_array() || roster.size() != season.at("arenas").size())
        throw std::runtime_error("");
    for (const auto& row : hp)
        if (!row.is_array() || row.size() != roster.size())
            throw std::runtime_error("");

    const auto schedule = std::to_string(season.value("schedule", 0u));
    if (policy.contains("by_schedule") && policy.at("by_schedule").contains(schedule)) {
        const auto& values = policy.at("by_schedule").at(schedule);
        if (grid.size() != 6 || values.size() != roster.size())
            throw std::runtime_error("");
        hp = nlohmann::json::array();
        for (size_t d = 3; d < grid.size(); ++d) {
            auto row = nlohmann::json::array();
            std::set<unsigned> seen;
            for (const auto& enemy : grid.at(d)) {
                const auto id = std::to_string(enemy.get<unsigned>());
                const auto title = season.at("monster_display").at(id).at("title_id").get<unsigned>();
                const auto& tiers = values.at(std::to_string(title));
                if (!seen.insert(title).second || tiers.size() != 3)
                    throw std::runtime_error("");
                row.push_back(tiers.at(d - 3));
            }
            if (row.size() != roster.size()) throw std::runtime_error("");
            hp.push_back(row);
        }
    }
    for (const auto& row : hp) for (const auto& value : row)
        if (!value.is_number_unsigned() || !value.get<uint64_t>()
            || value.get<uint64_t>() > std::numeric_limits<uint32_t>::max())
            throw std::runtime_error("");
    return hp;
}
}

#pragma endregion

#pragma region stygian_variants.hpp
#pragma once
#include <nlohmann/json.hpp>
#include <algorithm>
#include <cctype>
#include <filesystem>
#include <iomanip>
#include <map>
#include <set>
#include <sstream>
#include <stdexcept>
#include <vector>

namespace astralia::update::stygian_variants {
using Row = nlohmann::json;
using Names = std::set<std::string>;

inline std::string lower(std::string s) {
    for (auto &c : s)
        c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    return s;
}

inline std::string stem(uint64_t hash) {
    std::ostringstream out;
    out << std::hex << std::setfill('0') << std::setw(8) << uint32_t(hash >> 8);
    return out.str();
}

inline bool challenge(const std::string &s) {
    return lower(s).find("leylinechallenge") != std::string::npos;
}

inline Row signature(Row row, bool family) {
    row.erase("id");
    row.erase("nameTextMapHash");
    if (family) {
        row.erase("affix");
        row.erase("combatConfigHash");
    }
    return row;
}

struct Variant {
    unsigned id;
    Row family, combat, preload;
    Names traits;
    bool low = false, high = false, enhanced = false, marked = false, dedicated = false;
    uint64_t label = 0;
    std::string file;
};

inline Variant describe(const Row &monster, const std::map<unsigned, Names> &affixes, const Row &preload,
                        const std::map<unsigned, std::string> &gadgets, const std::filesystem::path &dir,
                        const auto &read) {
    Variant v{};
    v.id = monster.at("id").get<unsigned>();
    v.label = monster.value("nameTextMapHash", 0ull);
    v.family = signature(monster, true);
    v.combat = signature(monster, false);
    const auto key = std::to_string(v.id);
    for (const auto &group : preload)
        if (group.is_object() && group.contains(key)) {
            if (!v.preload.is_null())
                throw std::runtime_error("");
            v.preload = group.at(key);
        }
    for (auto &id : monster.value("affix", Row::array())) {
        if (auto it = affixes.find(id.get<unsigned>()); it != affixes.end())
            v.traits.insert(it->second.begin(), it->second.end());
    }
    for (const auto &ability : v.traits) {
        auto name = lower(ability);
        v.low |= challenge(name) && name.ends_with("_levellow");
        v.high |= challenge(name) && name.ends_with("_highlevelmark");
        v.enhanced |= name.ends_with("_elite") || name.ends_with("_isabyss");
        v.marked |= challenge(name);
    }
    if (v.preload.contains(Row::json_pointer("/gadgets/onCreate"))) {
        for (auto &id : v.preload.at("gadgets").at("onCreate")) {
            auto it = gadgets.find(id.get<unsigned>());
            if (it != gadgets.end() && challenge(it->second))
                v.dedicated = true;
        }
    }
    auto hash = monster.value("combatConfigHash", 0ull);
    auto path = dir / (stem(hash) + ".json");
    if (hash && std::filesystem::is_regular_file(path)) {
        v.file = path.filename().string();
        auto cfg = read(path);
        for (const auto &a : cfg.value("abilities", Row::array()))
            v.dedicated |= challenge(a.value("abilityName", ""));

        v.marked |= cfg.dump().find("LeyLineChallenge_MonsterLevelHigh") != std::string::npos;
    }
    return v;
}

inline Row select(const std::vector<Variant> &all, const Row &config, unsigned difficulty,
                  const std::vector<unsigned> &tier_ids) {
    const auto icon = config.at("specialMonsterIcon").get<std::string>();
    const auto level = config.at("id").get<unsigned>();
    auto fail = []() -> void {
        throw std::runtime_error("");
    };
    if (all.empty() || tier_ids.empty())
        fail();
    if (std::find(tier_ids.begin(), tier_ids.end(), level) == tier_ids.end())
        fail();
    const bool high = difficulty >= 5;
    const bool initial = level == tier_ids.front();
    std::map<Row, std::vector<const Variant *>> cohorts;
    for (auto &v : all)
        cohorts[v.family].push_back(&v);
    std::vector<const Variant *> pool;
    std::string method;
    const auto direct = config.value("monsterId", config.value("monsterID", 0u));
    if (direct || all.size() == 1) {
        for (auto &v : all)
            if (!direct || v.id == direct)
                pool.push_back(&v);
        method = direct ? "level-reference" : "unique-icon";
    } else {

        std::vector<std::vector<const Variant *>> marked, repeated;
        for (const auto &[_, group] : cohorts) {
            if (std::any_of(group.begin(), group.end(), [](auto v) { return v->marked || v->dedicated; }))
                marked.push_back(group);
            if (group.size() == tier_ids.size())
                repeated.push_back(group);
        }
        auto &eligible = marked.empty() ? repeated : marked;
        if (eligible.size() != 1)
            fail();
        pool = eligible.front();
        method = marked.empty() ? "shared-combat-family" : "challenge-family";
        auto keep = [&](auto predicate) { std::erase_if(pool, [&](auto v) { return !predicate(*v); }); };
        auto any = [&](auto predicate) {
            return std::any_of(pool.begin(), pool.end(), [&](auto v) { return predicate(*v); });
        };
        if (any([](auto &v) { return v.low || v.high; })) {
            keep([&](auto &v) { return high ? v.high : v.low; });
            method += "+level-affix";
        }
        if (any([](auto &v) { return v.dedicated; }) && any([](auto &v) { return !v.dedicated; })) {
            keep([&](auto &v) { return v.dedicated == high; });
            method += "+challenge-dependencies";
        }
        if (any([](auto &v) { return v.enhanced; }) && any([](auto &v) { return !v.enhanced; })) {
            keep([&](auto &v) { return v.enhanced != initial; });
            method += "+enhanced-affix";
        }
    }
    if (pool.empty())
        fail();
    const auto &first = *pool.front();
    if (pool.size() > 1 && first.preload.is_null())
        fail();
    for (auto v : pool) {
        if ((high && v->low) || (!high && v->high))
            fail();
        if (v->combat != first.combat || v->preload != first.preload)
            fail();
    }

    std::map<uint64_t, const Variant *> equivalents;
    for (auto v : pool)
        if (!equivalents.emplace(v->label, v).second)
            fail();

    auto begin = tier_ids.begin();
    if (method.ends_with("+enhanced-affix") && first.enhanced)
        ++begin;
    const auto rank = std::distance(begin, std::find(begin, tier_ids.end(), level));
    auto choice = std::next(equivalents.begin(), rank % pool.size())->second;
    Row ids = Row::array();
    for (auto [_, v] : equivalents)
        ids.push_back(v->id);
    return {{"level_config", level},
            {"icon", icon},
            {"monster", choice->id},
            {"method", method},
            {"equivalent_ids", ids},
            {"affix_abilities", choice->traits},
            {"combat_hash", choice->combat.value("combatConfigHash", 0ull)},
            {"has_preload", !choice->preload.is_null()},
            {"dedicated", choice->dedicated}};
}
}

#pragma endregion

#pragma region trial_roster.hpp
#pragma once
#include <nlohmann/json.hpp>
#include <algorithm>
#include <map>
#include <set>
#include <charconv>
#include <sstream>
#include <stdexcept>

namespace astralia::update {
inline bool locks_trial_team(const std::string& type){
    return type=="QUEST_EXEC_GRANT_TRIAL_AVATAR_AND_LOCK_TEAM" ||
           type=="QUEST_EXEC_GRANT_TRIAL_AVATAR_AND_LOCK_TEAM_V2" ||
           type=="QUEST_EXEC_GRANT_TRIAL_AVATAR_BATCH_AND_LOCK_TEAM_V2";
}

inline nlohmann::json compile_mirror_teams(nlohmann::json steps, const nlohmann::json& trials,
                                         const nlohmann::json& avatars, const nlohmann::json& dungeons) {
    using Json = nlohmann::json;
    std::sort(steps.begin(), steps.end(), [](const Json& a, const Json& b) {
        return std::pair{a.value("order",0u),a.value("subId",0u)}
             < std::pair{b.value("order",0u),b.value("subId",0u)};
    });
    std::map<unsigned, const Json*> trial_by_id, avatar_by_id, dungeon_by_id;
    for (const auto& v : trials) trial_by_id.emplace(v.at("trialAvatarId"), &v);
    for (const auto& v : avatars) avatar_by_id.emplace(v.at("id"), &v);
    for (const auto& v : dungeons) dungeon_by_id.emplace(v.at("id"), &v);
    auto number = [](const std::string& text) {
        unsigned n = 0;
        auto [end, ec] = std::from_chars(text.data(), text.data() + text.size(), n);
        if (ec != std::errc{} || end != text.data() + text.size() || !n)
            throw std::runtime_error("");
        return n;
    };
    Json active, teams = Json::object();
    std::string release;
    for (size_t pos=0; pos<steps.size(); ++pos) {
        const auto& step=steps[pos];
        const unsigned sub = step.at("subId");
        if (!active.is_null()) teams[std::to_string(sub)] = active;
        for (const auto& action : step.value("finishExec", Json::array())) {
            const auto type = action.value("type", "");
            if (!active.is_null() && type == release) {
                if (teams.contains(std::to_string(sub))) teams.at(std::to_string(sub))["unlock"] = true;
                active = nullptr;
            } else if (type == "QUEST_EXEC_UNLOCK_DUNGEON_MIRROR_AVATAR_TEAM") {
                if (!active.is_null() && active.at("dungeon") == number(action.at("param").at(0))) {
                    teams.at(std::to_string(sub))["unlock"] = true;
                    active = nullptr;
                }
            } else if (type == "QUEST_EXEC_LOCK_DUNGEON_MIRROR_AVATAR_TEAM" || type == "QUEST_EXEC_LOCK_MIRROR_AVATAR_TEAM" || locks_trial_team(type)) {
                const auto& params = action.at("param");
                const bool grant=locks_trial_team(type), v2=grant&&type.ends_with("_V2");
                const unsigned dungeon = type == "QUEST_EXEC_LOCK_DUNGEON_MIRROR_AVATAR_TEAM" ? number(params.at(4)) : 0;
                release=dungeon?"":grant?(v2?"QUEST_EXEC_UNLOCK_AVATAR_TEAM_V2":"QUEST_EXEC_UNLOCK_AVATAR_TEAM"):"QUEST_EXEC_UNLOCK_MIRROR_AVATAR_TEAM";
                const auto& trials_arg=params.at(v2?1:0);

                if (!dungeon && trials_arg=="0") { active=nullptr; continue; }
                unsigned scene = dungeon ? dungeon_by_id.at(dungeon)->at("sceneId").get<unsigned>()
                                               : step.value("guideScene",0u);
                if(grant&&!scene){
                    std::set<unsigned> locations;
                    for(const auto& candidate:steps)
                        if(auto id=candidate.value("guideScene",0u))locations.insert(id);
                    if(locations.size()==1)scene=*locations.begin();
                    else if(pos+1<steps.size())scene=steps[pos+1].value("guideScene",0u);
                }
                if(grant&&!scene)throw std::runtime_error("");
                if (!scene) { active=nullptr; continue; }
                Json variants = Json::array();
                std::istringstream sets(trials_arg.get<std::string>());
                for (std::string set; std::getline(sets, set, ';');) {
                    std::istringstream ids(set);
                    Json members = Json::array();
                    std::set<unsigned> seen;
                    for (std::string token; std::getline(ids, token, ',');) {
                        const unsigned id = number(token);
                        const auto& trial = *trial_by_id.at(id);
                        const auto& args = trial.at("trialAvatarParamList");
                        const unsigned avatar = args.at(0);
                        const unsigned index = trial.value("trialSkillDepotId", 0u);
                        const auto& row = *avatar_by_id.at(avatar);
                        const unsigned depot = index ? row.at("candSkillDepotIds").at(index - 1).get<unsigned>()
                                                     : row.at("skillDepotId").get<unsigned>();
                        if (!seen.insert(avatar).second || members.size() >= 4 || !depot || args.at(1) == 0)
                            throw std::runtime_error("");
                        members.push_back({{"trial", id}, {"avatar", avatar}, {"level", args.at(1)}, {"depot", depot}});
                        if (trial.value("isDynamicLevel",false)) members.back()["dynamic"]=true;
                    }
                    if (members.empty()) throw std::runtime_error("");
                    variants.push_back(std::move(members));
                }
                if (variants.empty()) throw std::runtime_error("");
                active = {{"source", sub}, {"dungeon", dungeon}, {"scene", scene},
                          {"level", dungeon ? dungeon_by_id.at(dungeon)->value("showLevel",0u) : 0u}, {"variants", std::move(variants)}};
            }
        }
    }
    return teams;
}

inline nlohmann::json latest_trial_pair(const nlohmann::json& trials, const nlohmann::json& activities,
                                       const nlohmann::json& dungeons, nlohmann::json& unresolved) {
    using Json = nlohmann::json;
    std::map<unsigned, unsigned> avatars;
    for (const auto& row : trials) {
        auto params = row.value("trialAvatarParamList", Json::array());
        if (params.empty() || !params.front().is_number_unsigned()) continue;
        if (auto id = row.value("trialAvatarId", 0u)) avatars[id] = params.front().get<unsigned>();
    }
    std::map<unsigned, Json, std::greater<>> by_index;
    for (const auto& row : activities) {
        unsigned index = row.value("trialAvatarIndexId", 0u);
        if (index) by_index[index] = row;
    }
    std::set<unsigned> seen;
    Json roster = Json::array();
    for (const auto& [index, row] : by_index) {
        const auto trial = row.value("trialAvatarId", 0u);
        const auto avatar = avatars.find(trial);
        if (avatar == avatars.end() || !avatar->second) {
            unresolved.push_back({{"reason", "trial_avatar_unresolved"}, {"index", index}, {"trial", trial}});
            continue;
        }
        if (!seen.insert(avatar->second).second) continue;
        const auto reward = row.value("firstPassReward", 0u);
        const auto dungeon = row.value("dungeonId", 0u);
        roster.push_back({{"avatar", avatar->second}, {"index", index}, {"reward", reward}, {"dungeon", dungeon}});
        if (!reward) unresolved.push_back({{"reason", "trial_reward_missing"}, {"index", index}});
        if (!dungeon || std::none_of(dungeons.begin(), dungeons.end(), [&](const Json& d) {
            return d.value("id", 0u) == dungeon && d.value("type", "") == "DUNGEON_ACTIVITY" && d.value("sceneId", 0u);
        })) unresolved.push_back({{"reason", "trial_dungeon_unresolved"}, {"index", index}});
        if (roster.size() == 2) break;
    }
    return roster;
}
}

#pragma endregion

#pragma region profile_workspace.hpp
#pragma once

#include <filesystem>
#include <initializer_list>
#include <random>
#include <stdexcept>

namespace astralia::update {
namespace fs = std::filesystem;

inline fs::path temporary_directory(const fs::path& root) {
    fs::create_directories(root);
    std::random_device source;
    for (int i = 0; i < 64; ++i) {
        const auto candidate = root / (".work-" + std::to_string(source()) + "-" + std::to_string(source()));
        if (fs::create_directory(candidate)) return candidate;
    }
    throw std::runtime_error("");
}

class ProfileWorkspace {
    bool owned = true;

    static fs::path create(const fs::path& workspace, const fs::path& requested) {
        if (requested.empty()) return temporary_directory(workspace / "target/update");
        fs::create_directories(requested.parent_path());
        if (!fs::create_directory(requested)) throw std::runtime_error("");
        return requested;
    }

public:
    const fs::path path;

    explicit ProfileWorkspace(const fs::path& workspace, const fs::path& requested = {})
        : path(create(workspace, requested)) {}
    ProfileWorkspace(const ProfileWorkspace&) = delete;
    ProfileWorkspace& operator=(const ProfileWorkspace&) = delete;

    ~ProfileWorkspace() {
        if (owned) {
            std::error_code ec;
            fs::remove_all(path, ec);
        }
    }

    void keep() noexcept { owned = false; }

    void check_output(const fs::path& output, std::initializer_list<fs::path> inputs = {}) const {
        if (fs::is_symlink(fs::symlink_status(output))) throw std::runtime_error("");
        auto outside = [](const fs::path& dir, const fs::path& item) {
            if (item.empty()) return;
            for (auto p = fs::weakly_canonical(item); !p.empty(); p = p.parent_path()) {
                if (fs::exists(p) && fs::equivalent(dir, p)) throw std::runtime_error("");
                if (p == p.root_path()) break;
            }
        };
        outside(path, output);
        if (fs::exists(output)) {
            outside(output, path);
            for (const auto& input : inputs) outside(output, input);
        }
    }

    void publish(const fs::path& output, bool replace, bool require_combat) {
        check_output(output);
        const auto staged = path / "out";
        const auto combat = staged / "resources/combat";
        if (!fs::is_regular_file(staged / "manifest.json") ||
            (require_combat && (!fs::is_directory(combat) || fs::is_empty(combat))))
            throw std::runtime_error("");
        const auto previous = path / "previous";
        const bool existing = fs::exists(output);
        if (existing) {
            if (!replace || !fs::is_directory(output) || fs::exists(previous))
                throw std::runtime_error("");
            fs::rename(output, previous);
        }
        try {
            fs::rename(staged, output);
        } catch (...) {
            if (existing) {
                keep();
                fs::rename(previous, output);
                owned = true;
            }
            throw;
        }
    }
};
}

#pragma endregion

#pragma region update.hpp
#pragma once

#include "profile_workspace.hpp"
#include <filesystem>
#include <cstdint>
#include <map>
#include <nlohmann/json.hpp>
#include <string>
#ifndef _WIN32
#include <sys/types.h>
#endif
#include <vector>

namespace astralia::update {

namespace fs = std::filesystem;
using Json = nlohmann::json;
using Options = std::map<std::string, std::string>;

inline const std::map<std::string, std::string> client_executables{
    {"CNCB", "YuanShen.exe"},
    {"OSCB", "GenshinImpact.exe"},
};

inline const std::string client_family_pattern = [] {
    std::string names;
    for (const auto& entry : client_executables) {
        if (!names.empty()) names += '|';
        names += entry.first;
    }
    return "(" + names + ")";
}();
inline constexpr char version_number_pattern[] = R"(([0-9]+\.[0-9]+\.[0-9]+))";
inline const std::string client_build_pattern = client_family_pattern + "Win" + version_number_pattern;

Json read_json(const fs::path& path);
void write_json(const fs::path& path, const Json& value);
std::string sha256(const fs::path& path);
std::string sha256_bytes(const std::vector<std::uint8_t>& bytes);
int run(const std::vector<std::string>& args, const fs::path& log);
#ifndef _WIN32
pid_t spawn_logged(const std::vector<std::string>& args, const fs::path& log,
                   const fs::path& directory = {});
#endif
void require(bool condition);
fs::path path_option(const Options& options, const std::string& key);
fs::path prepare_client(const fs::path& input, const fs::path& root,
                        const std::string& executable);
std::string launch_client(const fs::path& rozelle, const fs::path& root,
                          const fs::path& exe, const Json& config);

Json generate_protocol(const fs::path& raw, const fs::path& packet_ids,
                       const fs::path& recovery, const fs::path& client,
                       const std::string& build,
                       const fs::path& output, const fs::path& log);
Json generate_catalog(const fs::path& input, const fs::path& translations, const fs::path& against,
                      const std::string& build, const fs::path& output);

}

#pragma endregion

#pragma region world_presentation.hpp
#pragma once
#include "gadget_inputs.hpp"
#include "profile_io.hpp"
#include "profile_json.hpp"
#include "animator_parameter.hpp"
#define ASTRALIA_PROFILE_METADATA
#include "profile_metadata.hpp"

#include <algorithm>
#include <bit>
#include <cstdint>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <map>
#include <ostream>
#include <regex>
#include <string>
#include <string_view>

#include <nlohmann/json.hpp>

namespace astralia::update {

inline nlohmann::json compile_world_presentation(const std::filesystem::path& excel,
                                                 const std::filesystem::path& metadata,
                                                 const nlohmann::json& canonical,
                                                 const std::map<std::string, unsigned>& chest_states,
                                                 const GadgetInputs& gadget_inputs) {
    using Json = nlohmann::json;
    namespace fs = std::filesystem;
    Json result = Json::object();
    const auto& enums = object_field(canonical, "enums");
    const auto wire_enum = [&](const char* type, const char* name) {
        return object_field(object_field(enums, type), "values").value(name, -1);
    };
    const auto hp = wire_enum("ChangHpReason", "ChangeHpAddRevive");
    const auto item = wire_enum("PropChangeReason", "PropChangeItem");
    const auto statue = wire_enum("PropChangeReason", "PropChangeStatueRecover");
    const auto statue_hp = wire_enum("ChangHpReason", "ChangeHpAddStatue");
    const auto ability_reason = wire_enum("PropChangeReason", "PropChangeAbility");
    if (hp > 0 && item > 0 && statue > 0 && ability_reason > 0) {
        result["item_revive"] = {{"hp_reason", hp}, {"prop_reason", item},
            {"statue_reason", statue}, {"ability_reason", ability_reason}};
        const auto gain = wire_enum("ChangHpReason", "ChangeHpAddAbility");
        const auto loss = wire_enum("ChangHpReason", "ChangeHpSubAbility");
        if (gain > 0 && loss > 0) {
            result["item_revive"]["ability_gain"] = gain;
            result["item_revive"]["ability_loss"] = loss;
        }
        if (statue_hp > 0) result["item_revive"]["statue_hp_reason"] = statue_hp;
    }

    const auto integer_type = astralia::mizuki::profile::animator_integer_type(metadata);
    const auto argument = wire_enum("CombatTypeArgument", "CombatAnimatorParameterChanged");
    const auto forward = wire_enum("ForwardType", "ForwardToAll");
    if (!integer_type || chest_states.empty() || argument < 0 || forward < 0) {
        return result;
    }

    const auto asset_dir = excel.parent_path() / "_BinOutput/Gadget";
    if (!fs::is_regular_file(excel / "GadgetExcelConfigData.json") || !fs::is_directory(asset_dir)) {
        return result;
    }
    const auto& rows = gadget_inputs.rows();
    std::multimap<std::string, unsigned> prefabs;
    std::map<unsigned, Json> signatures;
    std::map<unsigned, std::uint64_t> prefab_hashes;
    for (const auto& row : rows) {
        const auto name = row.value("jsonName", std::string{});
        if (row.value("type", std::string{}) == "Chest" && !name.empty()) {
            if (const auto id = row.value("id", 0u)) {
                prefabs.emplace(name, id);
                prefab_hashes.emplace(id, row.value("prefabPathHash", std::uint64_t{}));
                auto signature = row;
                for (const auto* field : {"id", "jsonName", "prefabPathHash", "nameTextMapHash",
                                          "interactNameTextMapHash", "visionLevel"})
                    signature.erase(field);
                signatures.emplace(id, std::move(signature));
            }
        }
    }
    Json gadgets = Json::object();
    std::map<unsigned, Json> rules;
    for (const auto& file : fs::directory_iterator(asset_dir)) {
        if (!file.is_regular_file() || file.path().extension() != ".json") continue;
        const auto& models = gadget_inputs.at(file.path());
        if (!models.is_object()) continue;
        for (const auto& [model, config] : models.items()) {
            const auto [begin, end] = prefabs.equal_range(model);
            if (begin == end || !config.is_object()) continue;
            std::map<unsigned, std::map<std::string, int>> state_values;
            for (const auto& action : array_field(object_field(config, "gadgetAction"), "gadgetStateActionList")) {
                if (action.value("$type", std::string{}) != "ConfigGadgetStateSetAnimInt") continue;
                const auto name = action.value("intID", std::string{});
                const auto state_value = action.value("gadgetState", Json("Default"));
                if (name.empty()) continue;
                if (state_value.is_number_unsigned()) {
                    state_values[state_value.get<unsigned>()][name] = action.value("value", 0);
                } else if (state_value.is_string()) {
                    const auto state = state_value.get<std::string>();
                    if (state == "Default") state_values[0][name] = action.value("value", 0);
                    else if (const auto id = chest_states.find(state); id != chest_states.end())
                        state_values[id->second][name] = action.value("value", 0);
                }
            }
            Json rule = Json::object();
            for (const auto& [state, previous] : state_values) {
                if (!state) continue;
                for (const auto& [name, value] : state_values[0]) {
                    if (const auto old = previous.find(name); old != previous.end() && old->second != value)
                        rule[std::to_string(state)].push_back(Json::array({animator_hash(name), value}));
                }
            }
            if (rule.empty()) continue;
            for (auto id = begin; id != end; ++id) {
                const auto [old, inserted] = rules.emplace(id->second, rule);
                if (!inserted && old->second != rule) old->second = nullptr;
            }
        }
    }
    for (const auto& [id, rule] : rules) {
        if (!rule.is_null()) gadgets[std::to_string(id)] = rule;
    }
    Json locked_models = Json::object();
    if (const auto locked = chest_states.find("ChestLocked"); locked != chest_states.end()) {
        const auto state = std::to_string(locked->second);
        for (const auto& [model, id] : prefabs) {
            constexpr std::string_view prefix = "SceneObj_Chest_Default_";
            if (!model.starts_with(prefix)) continue;
            const auto counterpart = "SceneObj_Chest_Locked_" + model.substr(prefix.size());
            const auto [first, end] = prefabs.equal_range(counterpart);
            if (gadgets.contains(std::to_string(id))) continue;
            unsigned variant = 0;
            for (auto candidate = first; candidate != end; ++candidate) {
                const auto key = std::to_string(candidate->second);
                if (!gadgets.contains(key) || !gadgets.at(key).contains(state)
                    || signatures.at(id) != signatures.at(candidate->second)) continue;
                if (!variant) {
                    variant = candidate->second;
                    continue;
                }
                if (!prefab_hashes.at(variant) || prefab_hashes.at(variant) != prefab_hashes.at(candidate->second)
                    || gadgets.at(std::to_string(variant)) != gadgets.at(key)) {
                    variant = 0;
                    break;
                }
                variant = std::min(variant, candidate->second);
            }
            if (variant) locked_models[std::to_string(id)][state] = variant;
        }
    }
    result["locked_chest_models"] = std::move(locked_models);
    if (!gadgets.empty()) {
        result["chest_unlock"] = {{"argument", argument}, {"forward", forward},
            {"integer_type", integer_type}, {"gadgets", std::move(gadgets)}};
    }
    return result;
}

}

#pragma endregion

#pragma region resources/catalog.hpp
#pragma once

#include "../gadget_inputs.hpp"
#include "../profile_io.hpp"
#include "../profile_json.hpp"
#include <array>
#include <fstream>
#include <functional>
#include <future>
#include <map>
#include <mutex>
#include <optional>
#include <set>
#include <string_view>

namespace astralia::update {
struct DeobfBundle;
struct QuestWorldEffects;
}

namespace astralia::update::catalog {

Json read_json_optional(const fs::path& path);
const Json& shared_input(const fs::path& workspace, const char* name);
void expand_rotation(Json& row);

template <typename Document>
Document read_json_optional(const fs::path& path) {
    return read_resource_document(path,[](const auto& bytes){return Document::parse(bytes);});
}

class TextMaps {
    mutable std::mutex mutex_;
    mutable std::map<fs::path, std::shared_future<ProfileText>> tables_;
    std::shared_future<ProfileText> request(const fs::path& path, std::launch policy) const;
public:
    explicit TextMaps(const fs::path& directory);
    const ProfileText& get(const fs::path& path) const {
        return request(path, std::launch::deferred).get();
    }
};

struct EnglishText {
    const ProfileText& main;
    const ProfileText& medium;
    EnglishText(const TextMaps& maps, const fs::path& directory)
        : main(maps.get(directory / "TextMapEN.json")),
          medium(maps.get(directory / "TextMap_MediumEN.json")) {}

    std::string shop_label(const std::string& key) const {
        return (medium.contains(key) ? medium : main).value(key, {});
    }
};

Json compile_gcg_decks(const fs::path& excel, const DeobfBundle& bundle, const fs::path& out_dir,
                       const ProfileText& gcg_text_en);

std::uint32_t ability_name_hash(const std::string& s);
Json compile_boss_presentation(const fs::path& workspace, const fs::path& excel, const fs::path& out_dir);
Json compile_monsters(const fs::path& data_dir, const fs::path& excel, const fs::path& out_dir, Json titles);
struct IndexedAbility {
    std::string rel_path;
    Json def;
    std::vector<std::string> mod_order;
    bool has_server_action = false;
    std::set<unsigned> summon_monsters;
    std::set<unsigned> create_gadgets;
    std::set<unsigned> selected_gadgets;
    std::set<unsigned> projectiles;
};

struct EncounterAbilityFile {
    bool monster_source = false;
    std::string error;
    std::vector<std::pair<std::string, IndexedAbility>> definitions;
};
using EncounterFiles = std::vector<EncounterAbilityFile>;
std::future<EncounterFiles> read_encounter_files(const fs::path& data_dir);

Json compile_native_encounters(const std::string& build, const fs::path& data_dir,
                               const fs::path& out_dir, const fs::path& workspace, const fs::path& metadata,
                               const GadgetInputs& inputs, std::future<EncounterFiles> encounter_files);

Json compile_items(const fs::path& data_dir, const fs::path& excel, const fs::path& out_dir,
                   const Json& materials, const TextMaps& texts);
using FightProps = std::map<std::string, unsigned>;
Json compile_weapons(const FightProps& props, const fs::path& excel, const fs::path& out_dir);
Json compile_artifacts(const FightProps& props, const fs::path& excel, const fs::path& out_dir);
Json compile_avatar_promotions(const FightProps& props, const fs::path& excel, const fs::path& out_dir);
Json compile_bootstrap(const std::string& build, const fs::path& data_dir, const fs::path& out_dir,
                       const fs::path& combat_defaults);
int require_positive_enum_member(const DeobfBundle& bundle, std::string_view enum_name,
                                 std::string_view name);
Json validate_world_level_contract(const DeobfBundle& bundle);
Json compile_energy_and_bursts(const fs::path& workspace, const fs::path& data_dir, const fs::path& out_dir);
void apply_energy_talents(const fs::path& out_dir);
Json compile_special_energy_and_stamina(const fs::path& workspace, const fs::path& data_dir, const fs::path& out_dir);
Json compile_equipment_combat_passives(const FightProps& props, const fs::path& data_dir, const fs::path& out_dir);
Json compile_moonsign_and_combat_details(const fs::path& data_dir, const fs::path& out_dir,
                                         const GadgetInputs& inputs);
Json compile_artifact_recommends(const fs::path& data_dir, const fs::path& excel, const fs::path& out_dir,
                                 const TextMaps& texts);

Json compile_cosmetics_and_quests_and_recipes(const fs::path& data_dir, const fs::path& out_dir,
                                             QuestWorldEffects& effects, const Json& materials, const DeobfBundle& bundle,
                                             const TextMaps& texts, const fs::path& workspace);
std::string to_lower_ascii(std::string s);
Json compile_widgets(const fs::path& data_dir, const fs::path& out_dir, const GadgetInputs& inputs);
Json compile_combines(const fs::path& excel, const fs::path& out_dir, const Json& materials);
Json compile_stella_fortuna(const fs::path& excel, const fs::path& out_dir);
Json compile_shops(const fs::path& excel, const DeobfBundle& bundle, const fs::path& out_dir,
                   const EnglishText& texts, const Json& materials);
Json compile_offerings(const fs::path& data_dir, const fs::path& out_dir);
Json compile_fetter_rewards(const fs::path& excel, const fs::path& out_dir);
Json compile_battle_pass(const fs::path& excel, const fs::path& out_dir);
Json compile_anecdotes(const fs::path& excel, const fs::path& out_dir);
Json compile_reputation(const fs::path& data_dir, const fs::path& out_dir);
Json compile_expeditions(const fs::path& excel, const fs::path& out_dir, const Json& reward_previews);
Json compile_consumables(const Json& materials, const fs::path& out_dir);
Json compile_phlogiston(const fs::path& data_dir, const fs::path& out_dir, const GadgetInputs& inputs);

struct LevelObjects {
    std::map<std::string, std::set<unsigned>> worlds, rooms, dungeons;
    std::map<unsigned, std::string> levels;
    std::map<unsigned, std::set<unsigned>> groups, chest_groups, chests;
    std::map<unsigned, unsigned> offerings;
    std::map<std::pair<unsigned,std::string>, std::set<std::pair<unsigned,unsigned>>> indicators;
};

struct RewardTables {
    LevelObjects objects;
    using Rewards = std::set<std::pair<unsigned, unsigned>>;
    Json previews;
    Json dungeons = Json::array();
    std::map<std::string, std::set<unsigned>> named_items;
    unsigned item(const std::string& name) const;
    std::map<unsigned, unsigned> costs;
    std::map<std::pair<unsigned, unsigned>, std::set<unsigned>> previews_by_boss;
    std::map<std::pair<unsigned, unsigned>, Rewards> by_spawn;
    std::map<unsigned, Rewards> by_model;
    std::map<unsigned, std::set<unsigned>> dungeon_models;
    std::map<unsigned, std::set<unsigned>> group_models;
    unsigned weekly_model(const Json& row) const;
};
RewardTables load_rewards(const fs::path& excel, const Json& materials, const EnglishText& english);
Json compile_blossom_camps(
    const fs::path& workspace,
    const fs::path& data_dir,
    const fs::path& excel,
    const DeobfBundle& bundle,
    const Json& world_placements,
    const fs::path& out_dir, const GadgetInputs& inputs, const Json& materials, const RewardTables& rewards,
    const Json& flowers
);
Json compile_ore_mining(const fs::path& data_dir, const fs::path& excel, const fs::path& out_dir,
                        const GadgetInputs& inputs);
Json compile_local_legends(const fs::path& data_dir, const fs::path& out_dir, const Json& placements);
Json compile_npc_born(const fs::path& data_dir, const fs::path& out_dir);
Json compile_emojis(const fs::path& excel, const fs::path& out_dir);
Json compile_train_catalog(const fs::path& data, const fs::path& excel, const fs::path& out_dir, const GadgetInputs& inputs, const fs::path& workspace);
Json compile_regional_stamina(const fs::path& workspace, const fs::path& excel,
                              const DeobfBundle& bundle, const fs::path& out_dir);
Json compile_snezhnaya_content(const fs::path& data, const fs::path& excel, const fs::path& out_dir,
                              const Json& materials, const Json& excel_tables);

const Json* resource_alias(const Json& row, std::initializer_list<const char*> names);
unsigned unsigned_alias(const Json& row, std::initializer_list<const char*> names);
using EnumMembers = std::vector<std::pair<std::string, int>>;
using PositiveEnumVisitor = std::function<void(const std::string& type, const std::string& member, unsigned value)>;
void visit_positive_enum_members(const DeobfBundle& bundle, const PositiveEnumVisitor& visit);
std::optional<EnumMembers> resource_enum(
    const DeobfBundle& bundle, const char* name, std::string_view marker);
unsigned prop_id_or_zero(const FightProps& props, const std::string& prop_type);
bool valid_vec3(float x, float y, float z);
bool preview_activity_gate(const Json& row, bool include_day_limits, unsigned day, const std::set<std::string>& watchers, bool registration_preview = false);
Json compile_beyond_doll(const fs::path& excel, const fs::path& out_dir, const Json& excel_tables,
                         const DeobfBundle& bundle, const Json& native_wardrobe);
Json compile_beyond_hall(const fs::path& data_dir, const fs::path& excel,
                         const DeobfBundle& bundle, const fs::path& out_dir,
                         const Json& excel_tables);
Json compile_weather_inputs(const fs::path& workspace, const fs::path& data_dir,
                            const fs::path& excel, const DeobfBundle& bundle, const fs::path& out_dir);
Json compile_extended_gameplay(const FightProps& props, const fs::path& workspace, const fs::path& data_dir, const fs::path& excel, const DeobfBundle& bundle,
                               const fs::path& out_dir,
                               const Json& excel_tables, const GadgetInputs& inputs, const std::string& build,
                               const Json& materials, const fs::path& metadata, const RewardTables& rewards);

fs::path lua_scene_directory(const fs::path& data_dir, unsigned scene);
bool read_lua_scene_transform(const fs::path& file, std::string_view marker,
                              std::string_view position_key, std::string_view rotation_key,
                              std::array<double, 3>& position, std::array<double, 3>& rotation);
bool read_lua_scene_spawn(const fs::path& data_dir, unsigned scene, std::array<double, 3>& position,
                          std::array<double, 3>& rotation);
Json compile_world_map(const fs::path& workspace, const fs::path& data_dir, const DeobfBundle& bundle, const fs::path& out_dir,
                       bool scene_creator_uid_verified, QuestWorldEffects& effects, const Json& placement_catalog, const GadgetInputs& inputs);
Json compile_events_and_open_states(const fs::path& excel, const DeobfBundle& bundle,
                                    unsigned stygian_schedule,
                                    const fs::path& out_dir);
Json compile_achievements(const fs::path& excel, const fs::path& out_dir);
Json const_value_params(const fs::path& excel, std::string_view name);
unsigned uint_parameter(const Json& params, std::size_t index);
Json compile_codex(const fs::path& excel, const fs::path& out_dir, unsigned rare_growth_red_point_id);
std::pair<unsigned, Json> compile_stygian(const fs::path& workspace, const fs::path& excel,
                                         const fs::path& out_dir);
Json compile_investigations(const fs::path& data_dir, const fs::path& out_dir, const Json& placement_catalog);
Json compile_gauge_pickups(const Json& materials);
Json compile_scene_gadgets(const fs::path& workspace, const fs::path& data_dir, const fs::path& out_dir,
                           const GadgetInputs& inputs, const Json& materials, const fs::path& metadata,
                           const LevelObjects& objects);

}

#pragma endregion

#pragma region resources/encounter_bindings.hpp
#pragma once
#include <charconv>
#include "catalog.hpp"
#include "../stygian_variants.hpp"

namespace astralia::update::catalog {

struct EncounterBindings {
    using Candidates = std::set<size_t>;
    using Paths = std::set<std::string>;
    std::map<unsigned, size_t> resolved;
    std::map<unsigned,Paths> expected;
    std::map<unsigned,Paths> equipment;
    std::map<unsigned,std::set<unsigned>> preload_gadgets;
    std::map<unsigned, std::string> methods;
    std::map<unsigned, Candidates> unresolved;
    std::map<std::string, std::set<uint64_t>> owners;
    std::map<unsigned,std::set<unsigned>> template_ids;
    std::set<unsigned> unknown_templates;
    std::map<unsigned, Paths> variant_errors;
    Json corroborated=Json::object();

    void refine_variants(const std::map<unsigned,const Json*>& rows, const auto& configs,
                         const std::map<unsigned,std::vector<std::string>>& affixes) {
        using namespace stygian_variants;
        constexpr std::string_view marker = "_highlevelmark";
        for (const auto& [id,row] : rows) {
            if (!resolved.contains(id) || methods.at(id)=="combat-hash" || template_ids.contains(id)) continue;
            Paths tags;
            for (unsigned aid : row->value("affix",Json::array())) {
                auto it = affixes.find(aid);
                if (it == affixes.end()) continue;
                for (const auto& n : it->second) {
                    auto name = lower(n);
                    if (!name.ends_with(marker)) continue;
                    name.resize(name.size()-marker.size());
                    const auto sep = name.rfind('_');
                    if (sep!=std::string::npos && sep+1<name.size()) tags.insert(name.substr(sep));
                }
            }
            auto h = row->value("combatConfigHash",0ull);
            if (!h || tags.empty()) continue;
            const auto& base = configs[resolved.at(id)].abilities;
            const auto family = signature(*row,true);
            bool sibling = std::any_of(rows.begin(),rows.end(),[&](const auto& item) {
                const Json& other = *item.second;
                const auto peer = other.value("combatConfigHash",0ull);
                return peer && peer!=h && other.value("monsterName","")==row->value("monsterName","")
                    && signature(other,true)==family;
            });
            if (!sibling) continue;
            Candidates matches;
            for (const auto& suffix : tags) {
                if (std::any_of(base.begin(),base.end(),[&](const auto& n){return lower(n).ends_with(suffix);})) {
                    matches.insert(resolved.at(id));
                    continue;
                }
                for (size_t i=0;i<configs.size();++i) {
                    const auto& names = configs[i].abilities;
                    if (names.size()!=base.size() || names==base) continue;
                    bool valid = true;
                    for (size_t j=0;j<base.size();++j) {
                        if (names[j]!=base[j] && lower(names[j])!=lower(base[j])+suffix) {
                            valid=false;
                            break;
                        }
                    }
                    if (valid) matches.insert(i);
                }
            }
            if (matches.size()==1 && tags.size()==1) {
                resolved[id] = *matches.begin();
                methods[id] = "level-affix+distinct-hash+ability-family";
            } else {
                variant_errors[id]=tags;
                unresolved[id]=std::move(matches);
                resolved.erase(id);
                methods.erase(id);
            }
        }
    }

    static auto words(std::string_view name) {
        std::multiset<std::string> result;
        std::string word;
        auto flush = [&]{ if (!word.empty()) { result.insert(word); word.clear(); } };
        for (size_t i = 0; i < name.size(); ++i) {
            auto c = static_cast<unsigned char>(name[i]);
            if (!std::isalnum(c)) { flush(); continue; }
            if (i && std::isupper(c) && std::islower(static_cast<unsigned char>(name[i-1]))) flush();
            word += static_cast<char>(std::tolower(c));
        }
        flush();
        return result;
    }

    EncounterBindings(const std::map<unsigned,const Json*>& rows, const auto& configs,
                      const std::map<std::string,size_t>& stems,
                      const std::map<std::string,IndexedAbility>& abilities,
                      const Json& preload, const Json& bases = Json(), const Json& templates = Json(),
                      const std::map<unsigned,Paths>& gadget_preloads = {},
                      const std::map<unsigned,std::vector<std::string>>& affixes = {}) {
        std::map<Paths,Candidates> signatures;

        std::map<unsigned,Candidates> by_template;
        std::set<size_t> reserved;
        std::map<std::string,size_t> list_columns;
        for (const auto& entry : templates) {
            const auto id = entry.value("id",0u);
            if (!id) continue;
            auto& matches = by_template[id];
            for (const auto& field : entry) {
                if (!field.is_string()) continue;
                const auto key = stygian_variants::lower(fs::path(field.get<std::string>()).stem().string());
                if (auto it = stems.find(key); it != stems.end()) {
                    matches.insert(it->second);
                    reserved.insert(it->second);
                }
            }
        }
        for (const auto& base : bases)
            for (const auto& [key,field] : base.items())
                if (field.is_array() && !field.empty() && std::all_of(field.begin(),field.end(),
                    [&](const Json& v){return v.is_number_unsigned() && by_template.contains(v.get<unsigned>());}))
                    ++list_columns[key];
        std::erase_if(list_columns,[&](const auto& pair){return pair.second != bases.size();});
        for (const auto& base : bases) {
            const auto id = base.value("monsterId",0u);
            if (!id || !rows.contains(id)) continue;
            if (list_columns.size()!=1) { unknown_templates.insert(id); continue; }
            for (const auto& v : base.at(list_columns.begin()->first)) {
                const auto ref = v.get<unsigned>();
                template_ids[id].insert(ref);
                if (by_template.at(ref).size()!=1) unknown_templates.insert(id);
            }
        }
        std::map<uint64_t,Candidates> peers;
        std::map<uint64_t,Candidates> exact_peers;
        std::set<unsigned> equips;
        std::map<unsigned,Paths> equip_files;
        for (const auto& [id,row] : rows) {
            auto h = row->value("combatConfigHash", 0ull);
            if (h) owners[stygian_variants::stem(h)].insert(h);
            for (const auto& item : row->value("equips",Json::array()))
                if (item.is_number_unsigned() && item != 0) equips.insert(item.get<unsigned>());
        }
        const auto path_key = [](const std::string& path) {
            auto pos = path.find("_BinOutput/");
            return pos == std::string::npos ? std::string{} :
                fs::path(path.substr(pos)).replace_extension().generic_string();
        };
        std::map<size_t,Paths> startup_sources;
        std::map<unsigned,Paths> effects;
        std::map<std::string,Paths> patterns;
        std::map<std::string,Candidates> effect_owners, animation_owners;
        auto collect_patterns = [](auto&& visit, const Json& value, Paths& out) -> void {
            if (value.is_object() && value.contains("effectPattern") && value.at("effectPattern").is_string())
                out.insert(value.at("effectPattern").get<std::string>());
            if (value.is_structured()) for (const auto& child : value) visit(visit,child,out);
        };
        for (const auto& [stem,i] : stems) {
            if (owners.contains(stem) || reserved.contains(i)) continue;
            Paths paths;
            for (const auto& name : configs[i].abilities) {
                auto it = abilities.find(name);
                if (it == abilities.end()) { paths.clear(); break; }
                auto path = path_key(it->second.rel_path);
                if (path.empty()) { paths.clear(); break; }
                paths.insert(std::move(path));
            }
            if (paths.empty()) continue;
            signatures[paths].insert(i);
            startup_sources.emplace(i,paths);
            for (const auto& effect : configs[i].animation_effects) animation_owners[effect].insert(i);
            for (const auto& name : configs[i].abilities) {
                auto [it,inserted] = patterns.try_emplace(name);
                if (inserted) collect_patterns(collect_patterns,abilities.at(name).def,it->second);
                for (const auto& pattern : it->second) effect_owners[pattern].insert(i);
            }
        }
        for (const auto& group : preload) {
            if (!group.is_object()) continue;
            for (const auto& [key,record] : group.items()) {
                unsigned id;
                auto [end,err] = std::from_chars(key.data(), key.data()+key.size(), id);
                if (err != std::errc{} || end != key.data()+key.size()
                    || (!rows.contains(id) && !equips.contains(id))) continue;
                const Json::json_pointer field("/abilities/onCreate");
                const Json::json_pointer gadgets("/gadgets/onCreate");
                const Json::json_pointer combat("/effects/onCombat");
                if (rows.contains(id) && record.contains(combat))
                    for (const auto& v : record.at(combat))
                        if (v.is_string() && (effect_owners.contains(v.get_ref<const std::string&>())
                            || animation_owners.contains(v.get_ref<const std::string&>())))
                            effects[id].insert(v.get<std::string>());
                if (rows.contains(id) && record.contains(gadgets))
                    for (const auto& g : record.at(gadgets))
                        if (g.is_number_unsigned() && g != 0) preload_gadgets[id].insert(g.get<unsigned>());
                if (!record.contains(field)) continue;
                for (const auto& path : record.at(field)) {
                    if (!path.is_string()) continue;
                    auto resource = path_key(path.get<std::string>());
                    if (resource.empty()) continue;
                    if (rows.contains(id)) expected[id].insert(resource);
                    else equip_files[id].insert(std::move(resource));
                }
            }
        }
        for (const auto& [id,row] : rows) {
            auto h = row->value("combatConfigHash", 0ull);
            auto key = stygian_variants::stem(h);
            auto model = stygian_variants::lower(row->value("monsterName", ""));
            if (model.starts_with("monster_")) model.erase(0,8);
            auto family = stygian_variants::lower(row->value("lodPatternName",""));
            family = family.substr(0,family.find('_'));
            const auto prefix = family.empty() ? std::string("configmonster_") : "config" + family + "_";
            const auto exact = prefix + model;
            Candidates options;
            std::string method;

            for (const auto& item : row->value("equips",Json::array())) {
                if (!item.is_number_unsigned()) continue;
                if (auto it = equip_files.find(item.get<unsigned>()); it != equip_files.end())
                    equipment[id].insert(it->second.begin(),it->second.end());
            }
            if (unknown_templates.contains(id)) {
                unresolved[id] = {};
                continue;
            } else if (template_ids.contains(id)) {
                for (auto ref : template_ids.at(id)) options.insert(*by_template.at(ref).begin());
                method = "template-table";
            } else if (h && stems.contains(key)) {
                if (owners.at(key).size() != 1) { unresolved[id] = {stems.at(key)}; continue; }
                options.insert(stems.at(key));
                method = "combat-hash";
            } else {
                if (expected.contains(id)) {
                    const auto& files = expected.at(id);
                    if (auto found = signatures.find(files); found != signatures.end()) options = found->second;
                    if (options.empty() && equipment.contains(id) && !stems.contains(exact)) {
                        auto actor_files = files;
                        for (const auto& path : equipment.at(id)) actor_files.erase(path);
                        if (auto found = signatures.find(actor_files); found != signatures.end()) {
                            options = found->second;
                            method = "preload-without-equipment";
                        }
                    }

                    if (options.empty() && !model.empty()) {
                        for (const auto& [paths, group] : signatures) {
                            if (!std::includes(files.begin(), files.end(), paths.begin(), paths.end())) continue;
                            for (auto i : group) {
                                auto name = stygian_variants::lower(fs::path(configs[i].rel_path).stem().string());
                                if (!name.starts_with(prefix)) continue;
                                name.erase(0,prefix.size());
                                if (name == model || model.ends_with("_" + name) || model.starts_with(name + "_")
                                    || name.ends_with("_" + model) || name.starts_with(model + "_"))
                                    options.insert(i);
                            }
                        }
                    }
                }

                if (options.size()!=1 && effects.contains(id) && !model.empty()) {
                    const auto tokens = words(row->value("monsterName",""));
                    Candidates witnessed;
                    for (const auto& effect : effects.at(id)) {
                        if (!effect_owners.contains(effect)) continue;
                        const auto& owners_for_effect = effect_owners.at(effect);
                        if (owners_for_effect.size()!=1) continue;
                        auto idx = *owners_for_effect.begin();
                        if (!options.empty() && !options.contains(idx)) continue;
                        auto stem = fs::path(configs[idx].rel_path).stem().string();
                        if (!stygian_variants::lower(stem).starts_with(prefix)) continue;
                        auto parts = words(stem.substr(prefix.size()));
                        if (!std::includes(parts.begin(),parts.end(),tokens.begin(),tokens.end())) continue;
                        const auto& files = startup_sources.at(idx);
                        if (std::includes(expected[id].begin(),expected[id].end(),files.begin(),files.end()))
                            witnessed.insert(idx);
                    }
                    if (witnessed.size()==1) { options = witnessed; method = "preload+effect"; }
                }

                auto explains_preload = [&](size_t i) {
                    if (family.empty() || !expected.contains(id) || !startup_sources.contains(i)) return false;
                    const auto& sources = startup_sources.at(i);
                    const auto& files = expected.at(id);
                    return std::includes(sources.begin(),sources.end(),files.begin(),files.end());
                };
                if (stems.contains(exact) && !reserved.contains(stems.at(exact))
                    && (options.empty() || options.contains(stems.at(exact))
                        || (options.size()>1 && method.empty() && explains_preload(stems.at(exact))))) {
                    options = {stems.at(exact)};
                    method = "exact-model";
                } else {
                    if (method.empty()) method = "preload";

                    if (options.size() > 1 && !model.empty()) {
                        Candidates matches;
                        for (auto i : options) {
                            const auto stem = stygian_variants::lower(fs::path(configs[i].rel_path).stem().string());
                            if (stem.starts_with(exact + "_") || exact.starts_with(stem + "_")
                                || stem.ends_with("_" + model))
                                matches.insert(i);
                        }
                        if (matches.empty()) {
                            const auto tokens = words(row->value("monsterName",""));
                            for (auto i : options) {
                                auto stem = fs::path(configs[i].rel_path).stem().string();
                                if (stygian_variants::lower(stem).starts_with(prefix)
                                    && tokens == words(stem.substr(prefix.size()))) matches.insert(i);
                            }
                        }
                        if (!matches.empty()) { options = std::move(matches); method = "preload+model"; }
                    }
                }
            }

            if (options.empty() && !model.empty() && effects.contains(id) && expected.contains(id)) {
                Candidates compatible;
                const auto& files = expected.at(id);
                const auto family_name = prefix + model.substr(0,model.find('_')) + "_";
                for (const auto& effect : effects.at(id)) {
                    if (!animation_owners.contains(effect)) continue;
                    for (auto i : animation_owners.at(effect)) {
                        auto stem = stygian_variants::lower(fs::path(configs[i].rel_path).stem().string());
                        if (!stem.starts_with(family_name)) continue;
                        const auto& required = startup_sources.at(i);
                        if (std::includes(files.begin(),files.end(),required.begin(),required.end()))
                            compatible.insert(i);
                    }
                }
                if (preload_gadgets.contains(id) && !compatible.empty()) {
                    Paths attached;
                    for (auto gid : preload_gadgets.at(id)) {
                        if (!gadget_preloads.contains(gid)) { attached.clear(); break; }
                        const auto& sources = gadget_preloads.at(gid);
                        attached.insert(sources.begin(),sources.end());
                    }
                    Candidates complete;
                    if (!attached.empty()) for (auto i : compatible) {
                        auto combined = startup_sources.at(i);
                        if (combined == files) continue;
                        combined.insert(attached.begin(),attached.end());
                        if (combined == files) complete.insert(i);
                    }
                    if (complete.size()==1) {
                        options = std::move(complete);
                        method = "preload+animation+gadgets";
                    }
                }
                if (options.empty() && compatible.size()>1) options = std::move(compatible);
            }
            if (options.size() != 1) { unresolved[id] = options; continue; }
            resolved[id] = *options.begin();
            methods[id] = method;
            if (h && !template_ids.contains(id)) peers[h].insert(resolved[id]);
            if (h && method == "exact-model") exact_peers[h].insert(resolved[id]);
        }
        for (const auto& [id,row] : rows) {
            auto h = row->value("combatConfigHash", 0ull);
            if (!h || !peers.contains(h) || template_ids.contains(id) || unknown_templates.contains(id)) continue;
            const auto& matches = peers.at(h);
            if (matches.size() != 1) {

                if (exact_peers[h].size() != 1 || !resolved.contains(id) || methods[id] != "exact-model") {
                    auto& alternatives = unresolved[id];
                    alternatives.insert(matches.begin(), matches.end());
                    resolved.erase(id);
                    methods.erase(id);
                }
            } else if (!resolved.contains(id) &&
                       (unresolved[id].empty() || unresolved[id].contains(*matches.begin()))) {
                resolved[id] = *matches.begin();
                methods[id] = "shared-combat-hash";
                unresolved.erase(id);
            }
        }

        struct Evidence { Paths effects; std::set<unsigned> objects; };
        std::map<unsigned,std::pair<size_t,Evidence>> proposals;
        std::map<uint64_t,Candidates> votes;
        for (const auto& [id,i] : resolved) {
            const auto h=rows.at(id)->value("combatConfigHash",0ull);
            if (h && !template_ids.contains(id)) votes[h].insert(i);
        }
        for (const auto& [id,options] : unresolved) {
            if (options.size()<2 || !effects.contains(id) || !preload_gadgets.contains(id) ||
                !expected.contains(id) || template_ids.contains(id) || unknown_templates.contains(id)) continue;
            const auto& row=*rows.at(id);
            const auto h=row.value("combatConfigHash",0ull);
            if (!h || owners.at(stygian_variants::stem(h)).size()!=1) continue;
            if (std::any_of(options.begin(),options.end(),[&](auto i){
                return !startup_sources.contains(i) || reserved.contains(i);
            })) continue;
            const auto& files=expected.at(id);
            Evidence extra;
            auto append=[&](Evidence& to,const std::string& name) {
                auto it=abilities.find(name);
                if (it==abilities.end()) return false;
                auto [entry,added]=patterns.try_emplace(name);
                if (added) collect_patterns(collect_patterns,it->second.def,entry->second);
                to.effects.insert(entry->second.begin(),entry->second.end());
                to.objects.insert(it->second.projectiles.begin(),it->second.projectiles.end());
                to.objects.insert(it->second.create_gadgets.begin(),it->second.create_gadgets.end());
                return true;
            };
            bool verified=true;
            for (unsigned aid : row.value("affix",Json::array())) {
                if (!aid) continue;
                if (!affixes.contains(aid)) { verified=false; break; }
                for (auto& name : affixes.at(aid)) verified &= append(extra,name);
            }
            if (!verified) continue;
            for (unsigned item : row.value("equips",Json::array())) extra.objects.insert(item);
            std::map<std::string,Candidates> effect_matches;
            std::map<unsigned,Candidates> object_matches;
            for (auto i : options) {
                Evidence found;
                found.effects=configs[i].animation_effects;
                for (const auto& name : configs[i].abilities) {
                    const auto file=path_key(abilities.at(name).rel_path);
                    if (equipment.contains(id) && equipment.at(id).contains(file)) continue;
                    verified &= append(found,name);
                }
                for (auto& e : found.effects)
                    if (effects.at(id).contains(e) && !extra.effects.contains(e)) effect_matches[e].insert(i);
                for (auto g : found.objects)
                    if (preload_gadgets.at(id).contains(g) && !extra.objects.contains(g)) object_matches[g].insert(i);
            }
            if (!verified) continue;
            std::map<size_t,Evidence> distinct;
            for (auto& [effect,matches] : effect_matches)
                if (matches.size()==1) distinct[*matches.begin()].effects.insert(effect);
            for (auto& [object,matches] : object_matches)
                if (matches.size()==1) distinct[*matches.begin()].objects.insert(object);
            if (distinct.size()!=1) continue;
            const auto& [i,proof]=*distinct.begin();
            if (proof.effects.empty() || proof.objects.empty()) continue;
            const auto& startup=startup_sources.at(i);
            if (!std::includes(files.begin(),files.end(),startup.begin(),startup.end())) continue;
            auto consistent=[&](const auto& matches){
                return std::all_of(matches.begin(),matches.end(),[&](const auto& hit){return hit.second.contains(i);});
            };
            if (!consistent(effect_matches) || !consistent(object_matches)) continue;
            votes[h].insert(i);
            proposals.emplace(id,*distinct.begin());
        }
        for (const auto& [id,match] : proposals) {
            const auto h=rows.at(id)->value("combatConfigHash",0ull);
            if (votes.at(h).size()!=1) continue;
            const auto& [i,proof]=match;
            resolved[id]=i;
            methods[id]="preload+effect+projectile";
            auto& evidence=corroborated[std::to_string(id)];
            evidence={{"source",configs[i].rel_path},{"effects",proof.effects},{"gadgets",proof.objects}};
            for (auto candidate : unresolved.at(id)) evidence["candidates"].push_back(configs[candidate].rel_path);
            unresolved.erase(id);
        }
    }
};
}

#pragma endregion

#pragma region resources/encounter_consensus.hpp
#pragma once
#include "encounter_health.hpp"

namespace astralia::update::catalog::encounter_consensus {
using encounter_health::field;

inline Json common_entries(const std::vector<const Json*>& candidates) {
    Json out=Json::object();
    if (candidates.empty() || !candidates.front()->is_object()) return out;
    for (const auto& [name,value] : candidates.front()->items()) {
        if (std::all_of(candidates.begin(),candidates.end(),[&](const auto* other) {
                return other->contains(name) && other->at(name)==value;
            })) out[name]=value;
    }
    return out;
}

inline Json shared_config(const std::vector<const Json*>& candidates) {
    Json out=common_entries(candidates);
    auto merge=[&](const char* group,const char* key) {
        if (out.contains(group)) return;
        std::vector<const Json*> parts;
        for (auto* c : candidates) parts.push_back(&field(field(*c,group),key));
        auto shared=common_entries(parts);
        if (!shared.empty()) out[group][key]=std::move(shared);
    };
    merge("globalValue","initServerGlobalValues");
    if (!out.contains("combat")) {
        std::vector<const Json*> parts;
        for (auto* c : candidates) parts.push_back(&field(*c,"combat"));
        auto combat=common_entries(parts);
        merge("combat","attack_properties");
        if (!combat.empty()) out["combat"].update(combat);
    }
    return out;
}

inline Json extras(const Json& src,const std::set<std::string>& keys,const std::string& path) {
    Json result=Json::object();
    if (keys.empty()) return result;
    const auto& events=field(field(src,"combat"),"animEvents");
    for (const auto& [event, def] : events.items()) {
        for (const auto& extra : field(def,"attackInfo")) {
            for (const auto& key : keys) {
                if (!field(extra,key).is_number()) continue;
                auto& dst=result[event][key];
                if (!dst.is_null() && dst!=extra.at(key))
                    throw std::runtime_error("");
                dst=extra.at(key);
            }
        }
    }
    return result;
}
}

#pragma endregion

#pragma region resources/encounter_health.hpp
#pragma once
#include "catalog.hpp"
#include <cmath>
#include <limits>

namespace astralia::update::catalog::encounter_health {
using Names = std::set<std::string>;
inline const Json& field(const Json& value, const std::string& key) {
    static const Json empty;
    auto it = value.find(key);
    return it == value.end() ? empty : *it;
}
inline bool direct(const Json& op) {
    return !op.contains("predicates") && !op.contains("targetPredicates") && !op.contains("otherTargets")
        && (!op.contains("target") || op.at("target")=="Self");
}
inline bool action(const Json& actions, const std::string& type) {
    return std::any_of(actions.begin(),actions.end(),[&](const auto& op){return field(op,"$type")==type;});
}
inline bool contains_string(const Json& node,const std::string& key) {
    if (node.is_string()) return node==key;
    return node.is_structured() && std::any_of(node.begin(),node.end(),
        [&](const auto& v){return contains_string(v,key);});
}
inline double scalar(const Json& root,const Json& expr) {
    const auto& value = expr.is_string() ? field(field(root,"abilitySpecials"),expr.get<std::string>()) : expr;
    return value.is_number() ? value.get<double>() : std::numeric_limits<double>::quiet_NaN();
}

inline void compile_entries(const Json& source, const Json& names, const Json& defs, Json& rules,
                            const auto& diagnose) {
    const auto& skills = field(field(source,"aibeta"),"skills");
    for (const auto& name : names) {
        const auto& root=field(defs,name);
        for (const auto& mix : field(root,"abilityMixins")) {
            if (field(mix,"$type")!="AttachToNormalizedTimeMixin" || !direct(mix)) continue;
            const auto& state=field(mix,"stateID");
            const auto key=mix.value("modifierName","");
            const auto& mod=field(field(root,"modifiers"),key);
            if (!state.is_string() || !action(field(mod,"onAdded"),"LoseHP") ||
                !action(field(mod,"onThinkInterval"),"LoseHP")) continue;
            Names gates;
            for (const auto& skill : skills) {
                const auto& cast=field(skill,"castCondition");
                const auto& keys=field(cast,"globalValues");
                if (field(cast,"globalValuesTargetType")=="SELF" && keys.is_array() && keys.size()==1 &&
                    keys[0].is_string() && contains_string(field(skill,"stateIDs"),state.get<std::string>()))
                    gates.insert(keys[0].get<std::string>());
            }
            if (gates.empty()) continue;
            if (gates.size()!=1) { diagnose("ambiguous-entry-gate",name,key); continue; }
            const auto& gate=*gates.begin();
            Json limits=Json::array();
            bool gated=false, incomplete=false;
            for (const auto& controller : names) {
                const auto& logic=field(defs,controller);
                const auto& mods=field(logic,"modifiers");
                Names timers;
                for (const auto& [timer,m] : mods.items()) {
                    if (!m.contains("duration")) continue;
                    for (const auto& op : field(m,"onRemoved"))
                        if (direct(op) && field(op,"$type")=="SetGlobalValueV2" &&
                            field(op,"key")==gate && field(op,"value")==1) timers.insert(timer);
                }
                if (timers.size()<2) continue;
                Names counters, initial;
                for (const auto& m : mods) {
                    const auto& list=field(m,"onAdded");
                    bool reset=false;
                    for (const auto& op : list)
                        if (direct(op) && field(op,"$type")=="SetGlobalValueV2" &&
                            field(op,"key")==gate && op.value("value",Json(0))==0) reset=true;
                    for (const auto& op : list) {
                        if (!direct(op)) continue;
                        if (reset && field(op,"$type")=="AddGlobalValueV2" && field(op,"value")==1)
                            counters.insert(op.value("key",""));
                        if (field(op,"$type")=="ApplyModifier" && timers.contains(op.value("modifierName","")))
                            initial.insert(op.value("modifierName",""));
                    }
                }
                if (initial.size()!=1) continue;
                for (const auto& m : mods) for (const auto& op : field(m,"onAdded")) {
                    const auto timer=op.value("modifierName","");
                    if (field(op,"$type")!="ApplyModifier" || !timers.contains(timer) || initial.contains(timer)) continue;
                    const auto& preds=field(op,"predicates");
                    if (preds.empty()) continue;
                    gated=true;
                    if (!preds.is_array() || preds.size()!=1 || op.contains("otherTargets") ||
                        op.contains("targetPredicates") || op.contains("target")) { incomplete=true; continue; }
                    const auto& pred=preds.at(0);
                    const auto counter=pred.value("key","");
                    const auto cmp=pred.value("compareType","");
                    const double bound=scalar(logic,field(pred,"value"));
                    if (field(pred,"$type")!="ByTargetGlobalValue" || field(pred,"target")!="Target" ||
                        counter.empty() || !counters.contains(counter) ||
                        (cmp!="LessAndEqual" && cmp!="LessThan") || !std::isfinite(bound) ||
                        bound<0 || bound!=std::floor(bound) || bound>=std::numeric_limits<unsigned>::max()) {
                        incomplete=true; continue;
                    }
                    bool zero=false;
                    for (const auto& init : field(root,"onAdded")) {
                        if (!direct(init) || field(init,"$type")!="SetGlobalValueListV2") continue;
                        for (const auto& block : init) if (block.is_array())
                            for (const auto& v : block) if (field(v,"key")==counter && v.value("value",Json(0))==0)
                                zero=true;
                    }
                    const unsigned starts=static_cast<unsigned>(bound)+(cmp=="LessAndEqual");
                    if (!zero || !starts) { incomplete=true; continue; }
                    limits.push_back({{"max_starts",starts},{"gate",gate},{"counter",counter},
                        {"controller",controller},{"timer",timer},{"state",state}});
                }
            }
            if (!gated) continue;
            if (incomplete || limits.size()!=1) { diagnose("unresolved-entry-limit",name,key); continue; }
            rules[name.get<std::string>()][key]=limits.front();
        }
    }
}

inline bool feeds_heal(const Json& actions, const std::string& input) {
    Names amounts;
    auto collect = [&](auto&& visit,const Json& op) -> void {
        if (field(op,"$type")=="Predicated") {
            for (auto branch : {"successActions","failActions"})
                for (const auto& nested : field(op,branch)) visit(visit,nested);
        }
        if (field(op,"$type")!="SetGlobalValueV2" || !direct(op)) return;
        const auto& expr=field(op,"value");
        if (!expr.is_array() || expr.size()!=3 || expr[2]!="MUL") return;
        const auto& upper=field(op,"maxValue");
        if (!upper.is_string() || field(op,"useLimitRange")!=true) return;
        if ((expr[0]==input && expr[1]==upper) || (expr[1]==input && expr[0]==upper))
            if (field(op,"key").is_string()) amounts.insert(op.at("key").get<std::string>());
    };
    for (const auto& op : actions) {
        if (field(op,"$type")=="HealHP" && direct(op) && field(op,"amount").is_string()
            && amounts.contains(op.at("amount").get<std::string>())) return true;
        collect(collect,op);
    }
    return false;
}

inline void compile_heals(const Json& source, const Json& names, const Json& defs, const Json& extras,
                          Json& rules, const auto& diagnose) {
    struct Cast {std::string event; double ratio; std::map<std::string,double> writes;};
    std::vector<Cast> casts;
    for (const auto& name : names) {
        const auto& root=field(defs,name);
        const auto& start=field(root,"onAbilityStart");
        if (!action(start,"ApplyModifier")) continue;
        std::map<std::string,double> writes;
        Names specials;
        for (const auto& op : start) {
            if (!direct(op)) continue;
            if (field(op,"$type")=="SetGlobalValueV2") {
                const auto key=op.value("key","");
                auto value=scalar(root,field(op,"value"));
                if (key.empty() || !std::isfinite(value)) continue;
                writes[key]=value;
                if (field(op,"value").is_string()) specials.insert(key);
                continue;
            }
            if (field(op,"$type")!="ApplyModifier") continue;
            const auto mod=op.value("modifierName","");
            const auto& added=field(field(field(root,"modifiers"),mod),"onAdded");
            if (!action(added,"HealHP")) continue;
            Names inputs;
            for (const auto& input : specials)
                if (writes.at(input)>0 && feeds_heal(added,input)) inputs.insert(input);
            if (inputs.empty()) continue;
            if (inputs.size()!=1) {diagnose("ambiguous-heal-special",name,mod); continue;}
            auto input=*inputs.begin();
            auto cap=writes.at(input);
            rules[name.get<std::string>()][mod]={{"heal_key",input},{"max_input",cap},{"hook","onAdded"}};
            for (const auto& mix : field(root,"abilityMixins")) {
                if (field(mix,"$type")!="AttachToMultiNormalizedTimeMixin") continue;
                Names states;
                for (const auto& state : field(mix,"normalizedStateIDList"))
                    if (state.contains("stateID")) states.insert(state.at("stateID").get<std::string>());
                if (states.empty()) continue;
                for (const auto& skill : field(field(source,"aibeta"),"skills")) {
                    auto event=skill.value("name","");
                    if (!extras.contains(event) || !field(skill,"stateIDs").is_array()) continue;
                    if (states==skill.at("stateIDs").get<Names>()) casts.push_back({event,cap,writes});
                }
            }
        }
    }
    if (casts.empty()) return;
    for (const auto& name : names) {
        const auto& root=field(defs,name);
        const auto& mods=field(root,"modifiers");
        for (const auto& mix : field(root,"abilityMixins")) {
            if (field(mix,"$type")!="AttachModifierToGlobalValueMixin" || !direct(mix)) continue;
            auto phase=mix.value("globalValueKey","");
            const auto& steps=field(mix,"modifierNameSteps");
            const auto& bounds=field(mix,"valueSteps");
            if (!steps.is_array() || !bounds.is_array() || bounds.size()!=steps.size()+1) continue;
            for (size_t i=0;i<steps.size();++i) {
                if (!steps[i].is_string() || !bounds[i].is_number() || !bounds[i+1].is_number()) continue;
                auto& step=field(mods,steps[i].get<std::string>());
                for (const auto& branch : field(step,"onAttackLanded")) {
                    if (!action(field(branch,"targetPredicates"),"ByHitDamage")) continue;
                    std::string src,dst;
                    for (const auto& op : field(branch,"successActions")) {
                        if (field(op,"$type")=="SetGlobalValueByExtraInfo") {
                            src=op.value("srcKey","");
                            dst=op.value("dstKey","");
                        }
                        if (src.empty() || dst.empty() || field(op,"$type")!="ApplyModifier") continue;
                        auto mod=op.value("modifierName","");
                        const auto& removed=field(field(mods,mod),"onRemoved");
                        if (!feeds_heal(removed,dst)) continue;
                        Names outside;
                        std::set<double> values;
                        for (const auto& [event,params] : extras.items()) {
                            auto value=field(params,src);
                            if (!value.is_number() || value<=0) continue;
                            for (const auto& cast : casts) {
                                if (cast.event!=event || !cast.writes.contains(phase) || value!=cast.ratio) continue;
                                auto mode=cast.writes.at(phase);
                                if (mode<bounds[i] || mode>=bounds[i+1]) outside.insert(event);
                            }
                            if (!outside.contains(event)) values.insert(value.get<double>());
                        }
                        if (outside.empty()) continue;
                        if (values.empty()) {diagnose("unresolved-attack-input",name,mod);continue;}
                        rules[name.get<std::string>()][mod]={{"heal_key",dst},{"max_input",*values.rbegin()},
                            {"hook","onRemoved"},{"source_key",src},{"outside_phase",outside}};
                    }
                }
            }
        }
    }
}
inline Json compile(const Json& source, const Json& names, const Json& defs, const Json& extras,
                    const auto& diagnose) {
    Json rules=Json::object();
    compile_entries(source,names,defs,rules,diagnose);
    compile_heals(source,names,defs,extras,rules,diagnose);
    return rules;
}
}

#pragma endregion

#pragma region resources/encounter_hooks.hpp
#pragma once
#include "encounter_health.hpp"

namespace astralia::update::catalog::encounter_hooks {
using encounter_health::field;
using Names=std::set<std::string>;
using Pair=std::pair<std::string,std::string>;

inline Json hp_guard(const Json& op,const Json& next) {
    if ((field(op,"$type")!="HealHP" && field(op,"$type")!="LoseHP")
        || op.contains("otherTargets") || op.contains("targetPredicates")
        || (op.contains("target") && field(op,"target")!="Self")
        || !encounter_health::direct(next) || field(next,"$type")!="SetGlobalValueV2"
        || next.contains("useLimitRange") || !field(next,"key").is_string()
        || !field(next,"value").is_number()) return nullptr;
    const auto key=next.at("key").get<std::string>();
    const auto consumed=next.at("value").get<float>();
    if (key.empty() || !std::isfinite(consumed)) return nullptr;
    for (const auto& p : field(op,"predicates")) {
        if (field(p,"$type")!="ByTargetGlobalValue" || field(p,"key")!=key ||
            (p.contains("target") && field(p,"target")!="Self" && field(p,"target")!="Target") ||
            (p.contains("compareType") && field(p,"compareType")!="Equal" &&
                field(p,"compareType")!="NoneOrEqual") ||
            (p.contains("value") && !p.at("value").is_number())) continue;
        const auto ready=p.value("value",0.f);
        if (std::isfinite(ready) && ready!=consumed)
            return {{"key",key},{"ready",ready},{"consumed",consumed}};
    }
    return nullptr;
}

inline Json cleanup(const Json& rule) {
    Json out=Json::array();
    if (field(rule,"$type")!="AttachActionToModifierMixin" || !encounter_health::direct(rule)) return out;
    const auto& launch=field(rule,"onAdded");
    const auto& end=field(rule,"onRemoved");
    for (size_t i=0;i<end.size();++i) {
        const auto& action=end.at(i);
        if (field(action,"$type")!="KillGadgetV2" || !encounter_health::direct(action)) continue;
        const auto& id=field(field(action,"gadgetInfo"),"configID");
        if (!id.is_number_unsigned() || id==0) continue;
        if (std::any_of(launch.begin(),launch.end(),[&](const auto& op) {
            return field(op,"$type")=="TriggerBullet" && encounter_health::direct(op)
                && field(op,"bulletID")==id;
        })) out.push_back({{"index",i},{"gadget",id}});
    }
    return out;
}

inline unsigned selected_child(const Json& op) {
    const auto& selector=field(op,"otherTargets");
    const auto& id=field(selector,"configID");
    if (field(op,"$type")!="KillSelf" || field(op,"killSelfType")!="Normal" ||
        op.contains("target") || op.contains("predicates") || op.contains("targetPredicates") ||
        op.contains("duration") || op.contains("delay") ||
        field(selector,"$type")!="SelectTargetsByChildren" || selector.size()!=2 ||
        !id.is_number_unsigned() || id==0 || id>std::numeric_limits<unsigned>::max()) return 0;
    bool matched=false;
    for (const auto& value : op) {
        if (!value.is_array()) continue;
        if (matched || value.size()!=1 || !value.front().is_number_unsigned() || value.front()!=id) return 0;
        matched=true;
    }
    return matched ? id.get<unsigned>() : 0;
}

struct Aliases {
    std::map<std::string,std::string> ability, modifier;
    Json evidence=Json::array();
    std::string resolve(const std::string& key,bool mod) const {
        const auto& table=mod?modifier:ability;
        auto it=table.find(key);
        return it==table.end()?key:it->second;
    }
};
inline bool actions(const Json& v) {
    return v.is_array() && !v.empty() && std::all_of(v.begin(),v.end(),[](const auto& a) {
        return a.is_object() && field(a,"$type").is_string() &&
            (a.contains("doAfterDie") || a.contains("doOffStage"));
    });
}

inline Aliases discover(const Json& definitions,const Json& gadgets,
                        const auto& ability_events,const auto& modifier_events,Json& issues) {
    Aliases result;
    Names ability_keys(ability_events.begin(),ability_events.end());
    Names modifier_keys(modifier_events.begin(),modifier_events.end());
    Names fields;
    for (const auto& g : gadgets) {
        const auto& def=field(g,"definition");
        const auto& zone=field(def,"field");
        if (!zone.is_object() || (!zone.contains("shape") && !zone.contains("rawShape"))) continue;
        for (const auto& a : field(def,"abilities")) fields.insert(a.value("abilityName",""));
    }
    bool has_authority=false,has_enter=false,has_exit=false;
    std::map<std::string,Names> mirrors;
    std::map<Pair,Names> pairs;
    Names invalid_root,invalid_mod;
    for (const auto& [name,root] : definitions.items()) {
        has_enter|=root.contains("onFieldEnter");
        has_exit|=root.contains("onExit");
        for (const auto& [key,list] : root.items()) {
            if (ability_keys.contains(key)) continue;
            if (!actions(list)) { invalid_root.insert(key); continue; }
            if (!fields.contains(name)) continue;
            for (const auto& op : list) {
                if (op.value("$type","")!="ApplyModifier" && op.value("$type","")!="AttachModifier") continue;
                const auto mod=op.value("modifierName","");
                if (mod.empty() || !field(root,"modifiers").contains(mod) || !op.contains("target")) continue;
                for (const auto& [other,exit] : root.items()) {
                    if (key==other || ability_keys.contains(other) || !actions(exit)) continue;
                    for (const auto& undo : exit)
                        if (field(undo,"$type")=="RemoveModifier" && field(undo,"modifierName")==mod &&
                            field(undo,"target")==field(op,"target")) pairs[{key,other}].insert(name);
                }
            }
        }
        for (const auto& m : field(root,"modifiers")) {
            has_authority|=m.contains("onChangeAuthority");
            const auto& reconnect=field(m,"onReconnect");
            for (const auto& [key,list] : m.items()) {
                if (modifier_keys.contains(key)) continue;
                if (!actions(list)) { invalid_mod.insert(key); continue; }
                if (list==reconnect) mirrors[key].insert(name);
            }
        }
    }
    const auto ambiguous=[&](const std::string& hook,const auto& candidates) {
        Json evidence=Json::array();
        for (const auto& [key,names] : candidates)
            evidence.push_back({{"key",key},{"abilities",names}});
        issues.push_back({{"reason","unresolved-event-alias"},{"hook",hook},{"candidates",evidence}});
    };
    if (!has_authority && !mirrors.empty()) {
        const auto& [key,names]=*mirrors.begin();
        if (mirrors.size()==1 && names.size()>1 && !invalid_mod.contains(key)) {
            result.modifier["onChangeAuthority"]=key;
            result.evidence.push_back({{"scope","modifier"},{"hook","onChangeAuthority"},
                {"key",key},{"proof","identical-reconnect-lists"},{"abilities",names}});
        } else ambiguous("onChangeAuthority",mirrors);
    }
    if (!has_enter && !has_exit && !pairs.empty()) {
        const auto& [keys,names]=*pairs.begin();
        if (pairs.size()==1 && names.size()>1 && !invalid_root.contains(keys.first) &&
            !invalid_root.contains(keys.second)) {
            result.ability["onFieldEnter"]=keys.first;
            result.ability["onExit"]=keys.second;
            result.evidence.push_back({{"scope","ability"},{"hook","onFieldEnter"},{"key",keys.first},
                {"exit_key",keys.second},{"proof","paired-field-targets"},{"abilities",names}});
        } else ambiguous("onFieldEnter",pairs);
    }
    return result;
}
}

#pragma endregion

#pragma region resources/encounter_properties.hpp
#pragma once
#include "encounter_health.hpp"

namespace astralia::update::catalog::encounter_properties {
using encounter_health::field;
using encounter_health::direct;
using Names = std::set<std::string>;

inline bool defense(const Json& mod) {
    for (const auto& [key,_] : field(mod,"properties").items())
        if (key=="Actor_DefenceRatio" || key=="Actor_SubHurtDelta" ||
            (key.starts_with("Actor_") && (key.ends_with("SubHurtDelta") || key.ends_with("MuteHurtDelta"))))
            return true;
    return false;
}
inline bool self(const Json& op) {
    return !op.contains("otherTargets") && !op.contains("targetPredicates")
        && (!op.contains("target") || field(op,"target")=="Self");
}
inline bool attachment(const Json& op) {
    return self(op) && (field(op,"$type")=="ApplyModifier" || field(op,"$type")=="AttachModifier");
}

inline Json compile(const Json& root,const auto& diagnose) {
    const auto& mods=field(root,"modifiers");
    Names targets, relevant, removed, passives;
    for (const auto& [name,mod] : mods.items())
        if (defense(mod)) targets.insert(name);
    if (targets.empty()) return nullptr;
    const auto scan=[&](auto&& visit,const Json& node)->void {
        if (!node.is_structured()) return;
        if (field(node,"$type")=="RemoveModifier" || field(node,"$type")=="RemoveUniqueModifier")
            removed.insert(node.value("modifierName",""));
        for (const auto& v : node) visit(visit,v);
    };
    scan(scan,root);

    relevant=targets;
    for (bool changed=true;changed;) {
        changed=false;
        for (const auto& [name,mod] : mods.items()) {
            if (relevant.contains(name)) continue;
            for (const auto& op : field(mod,"onAdded"))
                if (attachment(op) && relevant.contains(op.value("modifierName",""))) {
                    changed|=relevant.insert(name).second;
                    break;
                }
        }
    }
    for (const auto& op : field(root,"onAdded")) {
        const auto key=op.value("modifierName","");
        if (attachment(op) && direct(op) && relevant.contains(key) && !removed.contains(key)
            && !field(mods,key).contains("duration")) passives.insert(key);
    }
    Json links=Json::object(),steps=Json::array();
    for (const auto& name : relevant) {
        const auto& actions=field(field(mods,name),"onAdded");
        for (size_t i=0;i<actions.size();++i) {
            const auto& op=actions.at(i);
            const auto key=op.value("modifierName","");
            if (attachment(op) && relevant.contains(key) && !field(mods,key).contains("duration"))
                links[name].push_back(i);
        }
    }
    const auto collect=[&](const Json& mixins,const std::string& manager) {
      for (const auto& mix : mixins) {
        const auto& type=field(mix,"$type");
        bool watch=type=="AttachModifierToSelfGlobalValueNoInitMixin";
        if (!watch && type!="AttachModifierToSelfGlobalValueMixin" && type!="AttachModifierToGlobalValueMixin") continue;
        if (!direct(mix) || (mix.contains("globalValueTarget") && field(mix,"globalValueTarget")!="Self")) continue;
        const auto& names=field(mix,"modifierNameSteps");
        const auto& bounds=field(mix,"valueSteps");
        const auto key=mix.value("globalValueKey","");
        if (!names.is_array() || !std::any_of(names.begin(),names.end(),[&](const Json& m){
            return m.is_string() && relevant.contains(m.get<std::string>());
        })) continue;
        if (key.empty() || !bounds.is_array() || bounds.size()!=names.size()+1 ||
            !std::all_of(bounds.begin(),bounds.end(),[](const Json& v){return v.is_number() && std::isfinite(v.get<double>());}) ||
            std::adjacent_find(bounds.begin(),bounds.end(),std::greater_equal<>())!=bounds.end()) {
            diagnose("invalid-property-steps",key);
            continue;
        }
        for (size_t i=0;i<names.size();++i) {
            if (!names[i].is_string()) continue;
            const auto name=names[i].get<std::string>();
            if (!relevant.contains(name) || field(mods,name).contains("duration")) continue;
            steps.push_back({{"key",key},{"low",bounds[i]},{"high",bounds[i+1]},
                             {"modifier",name},{"observed_only",watch}});
            if (!manager.empty()) steps.back()["manager"]=manager;
        }
      }
    };
    collect(field(root,"abilityMixins"),{});

    for (const auto& [name,mod] : mods.items())
        collect(field(mod,"modifierMixins"),name);
    return {{"targets",targets},{"startup",passives},{"links",links},{"steps",steps}};
}
}

#pragma endregion

#pragma region resources/encounter_states.hpp
#pragma once
#include "encounter_properties.hpp"

namespace astralia::update::catalog::encounter_states {
using encounter_health::field;
using encounter_health::direct;
using Names = std::set<std::string>;

struct Listener {
    std::string ability, modifier, axis;
    Names values;
    bool witness, property;
};

inline std::vector<Listener> listeners(const std::string& name,const Json& root,const Json& rules) {
    std::vector<Listener> result;
    const auto& mixins=field(root,"abilityMixins");
    const auto& mods=field(root,"modifiers");
    if (!mixins.is_array() || !mods.is_object()) return result;
    Names property;
    for (const auto& k : field(rules,"targets")) property.insert(k.get<std::string>());
    std::map<std::string,unsigned> references;
    auto count=[&](auto&& visit,const Json& node)->void {
        if (node.is_string()) {
            const auto& key=node.get_ref<const std::string&>();
            if (mods.contains(key)) ++references[key];
        } else if (node.is_structured()) for (auto& x : node) visit(visit,x);
    };
    count(count,root);
    for (auto& mix : mixins) {
        const auto type=mix.value("$type","");
        const bool pose=type=="AttachToPoseIDMixin";
        if (!pose && type!="AttachToStateIDMixin" && type!="AttachToAnimatorStateIDMixin") continue;
        const auto key=mix.value("modifierName","");
        if (!direct(mix) || key.empty() || !mods.contains(key) || mods.at(key).contains("duration")
            || mix.contains("stateID") || mix.contains("exclude") || mix.contains("isExclude")
            || mix.contains("reverse") || mix.contains("isReverse")) continue;
        const auto& states=field(mix,pose?"poseIDs":"stateIDs");
        if (!states.is_array() || states.empty()) continue;
        Names values;
        for (const auto& value : states) {
            if (pose && value.is_number_unsigned()) values.insert(value.dump());
            else if (!pose && value.is_string() && !value.get_ref<const std::string&>().empty())
                values.insert(value.get<std::string>());
            else {values.clear();break;}
        }
        if (values.empty()) continue;
        const bool exclusive = references[key]==1;
        if (exclusive || property.contains(key))
            result.push_back({name,key,type,std::move(values),exclusive,property.contains(key)});
    }
    return result;
}

inline Json compile(const Json& owners,const Json& definitions,const Json& sources) {
    std::map<std::string,std::vector<Listener>> index;
    for (const auto& [name,root] : definitions.items()) {
        auto rows=listeners(name,root,field(sources,name));
        if (!rows.empty()) index.emplace(name,std::move(rows));
    }
    Json result=Json::object();
    for (const auto& [id,names] : owners.items()) {
        std::map<std::string,std::vector<const Listener*>> groups;
        for (auto& name : names) {
            auto it=index.find(name.get_ref<const std::string&>());
            if (it!=index.end()) for (const auto& row : it->second) groups[row.axis].push_back(&row);
        }
        for (const auto& [axis,group] : groups) {
            if (group.size()<2 || !std::any_of(group.begin(),group.end(),[](const auto* t){return t->property;}))
                continue;
            bool linked=false;
            for (auto* target : group) if (target->property)
                for (auto* source : group) if (source->witness && source!=target &&
                    std::includes(target->values.begin(),target->values.end(),
                                  source->values.begin(),source->values.end())) linked=true;
            if (!linked) continue;
            for (auto* listener : group)
                result[id][axis].push_back({{"ability",listener->ability},{"modifier",listener->modifier},
                    {"values",listener->values},{"witness",listener->witness},{"property",listener->property}});
        }
    }
    return result;
}
}

#pragma endregion

#pragma region resources/featured.hpp
#pragma once
#include "catalog.hpp"
#include "wish_frames.hpp"
#include "../trial_roster.hpp"
#include <map>
#include <set>
#include <sstream>

namespace astralia::update::catalog {

inline void compile_wish_presentation(Json& banners, const Json& materials, const fs::path& excel,
                                      Json& issues) {
    const auto avatars=wish_avatar_styles(excel,[](const auto&,const auto&){});
    std::map<unsigned,Json> cards;
    for(const auto& row : materials) if(row.contains("itemUse")) for(const auto& op : row.at("itemUse")){
        if(op.value("useOp","")!="ITEM_USE_GAIN_AVATAR" || !op.contains("useParam") || op.at("useParam").empty())continue;
        const auto key=op.at("useParam").front().get<std::string>();
        if(avatars.contains(key)) cards[row.value("id",0u)]=avatars.at(key);
    }
    std::set<unsigned> weapons;
    for(const auto& row : read_json_optional(excel/"WeaponExcelConfigData.json"))
        if(row.value("gachaCardNameHash",0ULL)) weapons.insert(row.value("id",0u));
    for(auto& banner : banners) {
        if(!banner.contains("artwork") || banner.at("artwork").empty() || banner.at("five_stars").empty()) continue;
        const auto& ids=banner.at("five_stars");
        const auto item=ids.front().get<unsigned>();
        if(ids.size()==1 && cards.contains(item)) {
            auto style=cards.at(item);
            style["kind"]="avatar";
            const auto preview=banner.value("preview","");
            if(style.at("element")=="" || style.at("tab")=="" || preview.empty() ||
               preview.starts_with("UI_AvatarIcon_"))
                issues.push_back({{"item",item},
                                  {"style",style},{"preview",preview}});
            banner["presentation"]=std::move(style);
        } else if(std::ranges::all_of(ids,[&](const Json& id){return weapons.contains(id.get<unsigned>());})) {
            banner["presentation"]={{"kind","weapon"}};
        } else issues.push_back({{"items",ids}});
    }
}

inline std::vector<unsigned> release_number(const std::string& name) {
    const auto first = name.find_first_of("0123456789");
    if (first == std::string::npos) return {};
    std::istringstream in(name.substr(first));
    std::vector<unsigned> result;
    for (unsigned v; in >> v;) {
        result.push_back(v);
        if (in.eof()) return result;
        if (in.get() != '.') return {};
    }
    return {};
}

inline auto resource_history(const fs::path& workspace, const std::string& build) {
    const auto root = workspace / "profiles/generated";
    const auto now = release_number(build);
    std::map<std::vector<unsigned>, std::vector<fs::path>, std::greater<>> history;
    if (fs::is_directory(root)) for (const auto& d : fs::directory_iterator(root)) {
        if (d.is_symlink() || !d.is_directory()) continue;
        const auto label = d.path().filename().string();
        const auto version = release_number(label);
        if (version.empty() || version >= now) continue;
        const auto dir = d.path() / "resources";
        const auto meta = read_json_optional(dir / "resource-manifest.json");
        if (meta.is_object() && meta.value("client_build","") == label) history[version].push_back(dir);
    }
    return history;
}

inline Json featured_catalog(const fs::path& workspace,const fs::path& excel,
                             const std::string& build,const Json& materials,const Json& tabs) {
    Json diag={{"unresolved",Json::array()},{"by_type",Json::object()}};
    auto& issues=diag["unresolved"];
    auto roster=latest_trial_pair(read_json_optional(excel/"TrialAvatarExcelConfigData.json"),
        read_json_optional(excel/"TrialAvatarActivityDataExcelConfigData.json"),
        read_json_optional(excel/"DungeonExcelConfigData.json"),issues);
    std::map<std::string,std::set<unsigned>> cards;
    for(const auto& row:materials) if(row.contains("itemUse"))for(const auto& op:row.at("itemUse")){
        if(op.value("useOp","")!="ITEM_USE_GAIN_AVATAR" || !op.contains("useParam") || op.at("useParam").empty())continue;
        auto arg=op.at("useParam").front();
        if(arg.is_string() && row.value("id",0u)) cards[arg.get<std::string>()].insert(row.at("id").get<unsigned>());
    }
    diag["trials"]=roster;
    std::map<unsigned,std::string> sprites;
    for(const auto& row:read_json_optional(excel/"AvatarExcelConfigData.json")){
        auto key=std::to_string(row.value("id",0u));
        if(cards.contains(key)&&cards.at(key).size()==1&&row.contains("gachaImageNameHash")&&row.at("gachaImageNameHash").is_number_unsigned())
            sprites[*cards.at(key).begin()]=row.at("gachaImageNameHash").dump();
    }
    std::set<unsigned> codex,current;
    for(const auto& w:read_json_optional(excel/"WeaponCodexExcelConfigData.json"))codex.insert(w.value("weaponId",0u));
    for(const auto& w:read_json_optional(excel/"WeaponExcelConfigData.json")){
        auto id=w.value("id",0u);
        if(w.contains("gachaCardNameHash")&&w.at("gachaCardNameHash").is_number_unsigned())
            sprites[id]=w.at("gachaCardNameHash").dump();
        if(id && codex.contains(id) && w.value("rankLevel",0)==5 && w.contains("gachaCardNameHash"))current.insert(id);
    }
    const auto history = resource_history(workspace, build);
    for(const auto& t:tabs){
        auto key=std::to_string(t.value("gacha_type",0u));
        if(!t.contains("trial_slot")&&!t.contains("newest_weapons"))continue;
        auto& ids=diag["by_type"][key];
        ids=Json::array();
        if(t.contains("trial_slot")){
            auto i=t.at("trial_slot").get<size_t>();
            if(i<roster.size()){
                auto& matches=cards[roster.at(i).at("avatar").dump()];
                if(matches.size()==1)ids.push_back(*matches.begin());
            }
            if(ids.empty())issues.push_back({{"slot",i}});
            continue;
        }
        auto need=t.at("newest_weapons").get<size_t>();
        auto candidates=current;
        for(const auto& [version,dirs]:history){
            std::set<unsigned> old;
            bool conflict=false;
            for(const auto& dir:dirs){
                auto prev=read_json_optional(dir/"weapons.json");
                if(!prev.contains("rows"))continue;
                std::set<unsigned> snapshot;
                for(const auto& row:prev.at("rows"))if(row.value("id",0u))snapshot.insert(row.at("id").get<unsigned>());
                if(!old.empty() && old!=snapshot)conflict=true;
                old=std::move(snapshot);
            }
            if(conflict){issues.push_back({{"version",version}});break;}
            if(old.empty())continue;
            std::set<unsigned> delta;
            for(auto id:candidates)if(!old.contains(id))delta.insert(id);
            diag["comparisons"].push_back({{"version",version},{"added",delta}});
            if(ids.size()+delta.size()>need)break;
            for(auto id:delta){ids.push_back(id);candidates.erase(id);}
            if(ids.size()==need)break;
        }
        if(ids.size()!=need){
            issues.push_back({{"build",build},{"requested",need}});
            ids.clear();
        }
    }
    for(const auto& ids:diag.at("by_type"))for(const auto& item:ids){
        auto id=item.get<unsigned>();
        if(sprites.contains(id)&&sprites.at(id)!="0")diag["artwork"][item.dump()]=sprites.at(id);
        else issues.push_back({{"item",id}});
    }
    return diag;
}
}

#pragma endregion

#pragma region resources/mixed_wish.hpp
#pragma once
#include "catalog.hpp"
#include "wish_art.hpp"
#include <algorithm>
#include <map>
#include <set>

namespace astralia::update::catalog {

inline void append_mixed_wish(Json& banners, const Json& config, const fs::path& excel,
                              const Json& materials, Json& report) {
    if (!config.contains("mixed")) return;
    const auto& spec = config.at("mixed");
    const auto faction = spec.at("faction").get<std::string>();
    auto reject = [&]() {
        report["unresolved"].push_back({{"faction",faction}});
    };
    auto parent = std::ranges::find_if(config.at("tabs"), [&](const Json& row){
        return row.at("id") == spec.at("inherit");
    });
    if (parent == config.at("tabs").end()) return reject();
    const auto names = std::ranges::find_if(config.at("tabs"), [&](const Json& row){
        return row.at("id") == spec.at("title_from");
    });
    if (names == config.at("tabs").end()) return reject();
    auto source = std::ranges::find_if(banners, [&](const Json& row){
        return row.at("schedule_id") == parent->at("schedule_id")
            && row.at("gacha_type") == parent->at("gacha_type") && row.at("prefab") == parent->at("prefab");
    });
    if (source == banners.end()) {
        report["mixed"]={{"faction",faction},{"status","local collection superseded or unavailable"}};
        return;
    }
    WishArt art;
    try { art=mixed_wish_art(spec,*source); }
    catch (const std::runtime_error& error) { return reject(); }
    std::set<unsigned> tags, groups;

    auto visit = [&](auto& self, const Json& node) -> void {
        if (node.is_object() && node.value("$type","") == "ByHasFeatureTag")
            for (auto id : node.value("featureTagIDs",std::vector<unsigned>{})) if (id) tags.insert(id);
        if (node.is_structured()) for (const auto& child : node) self(self,child);
    };
    const auto team = read_json_optional(excel.parent_path()/"_BinOutput/Ability/Temp/ConfigAbility_Team.json");
    for (const auto& row : team) {
        if (!row.contains("Default")) continue;
        const auto& ability = row.at("Default");
        if (ability.value("abilityName","").find(faction) != std::string::npos) visit(visit,ability);
    }
    if (faction.empty() || tags.empty()) return reject();
    for (const auto& row : read_json_optional(excel/"FeatureTagGroupExcelConfigData.json"))
        for (auto tag : row.value("tagIDs",std::vector<unsigned>{}))
            if (tags.contains(tag)) groups.insert(row.at("groupID").get<unsigned>());
    std::map<std::string,std::map<unsigned,unsigned>> cards;
    for (const auto& row : materials) {
        if (!row.contains("itemUse") || !row.value("id",0u)) continue;
        for (const auto& op : row.at("itemUse")) {
            if (op.value("useOp","")!="ITEM_USE_GAIN_AVATAR" || !op.contains("useParam") || op.at("useParam").empty()) continue;
            cards[op.at("useParam").front().get<std::string>()][row.at("id").get<unsigned>()]=row.value("rankLevel",0u);
        }
    }
    std::map<std::string,unsigned> aliases;
    std::set<unsigned> five, four;
    for (const auto& a : read_json_optional(excel/"AvatarExcelConfigData.json")) {
        if (a.value("useType","")!="AVATAR_FORMAL" || !groups.contains(a.value("featureTagGroupID",0u))) continue;
        const auto avatar = a.at("id").dump();
        if (!cards.contains(avatar)) continue;
        const auto& options = cards.at(avatar);
        if (options.size()!=1) return reject();
        const auto [item,rank] = *options.begin();
        if (rank!=4 && rank!=5) return reject();
        (rank==5 ? five : four).insert(item);
        aliases[avatar]=item;
    }
    if (five.empty()) return reject();
    std::set<std::string> associations;
    for (const auto& row : read_json_optional(excel/"FetterInfoExcelConfigData.json"))
        if (row.contains("avatarId") && aliases.contains(row.at("avatarId").dump()))
            associations.insert(row.value("avatarAssocType",""));
    constexpr std::string_view assoc="ASSOC_TYPE_";
    if (associations.size()!=1 || !associations.begin()->starts_with(assoc))
        return reject();
    const auto region=associations.begin()->substr(assoc.size());
    std::set<unsigned> cities;
    for (const auto& row : read_json_optional(excel/"ReputationCityExcelConfigData.json")) {
        auto icon=row.value("cityIcon","");
        std::ranges::transform(icon,icon.begin(),[](unsigned char c){return std::toupper(c);});
        if (icon.ends_with("_"+region) && row.value("cityId",0u)) cities.insert(row.at("cityId").get<unsigned>());
    }
    if (cities.size()!=1) return reject();
    auto city=std::to_string(*cities.begin());
    auto title=names->at("title_id").get<std::string>();
    const auto start=title.find_first_of("0123456789");
    const auto end=title.find_first_not_of("0123456789",start);
    if (start==std::string::npos || end==std::string::npos || city.size()>end-start)
        return reject();
    title.replace(start,end-start,std::string(end-start-city.size(),'0')+city);
    const auto titles=read_json_optional(excel/"ManualTextMapConfigData.json");
    if (!std::ranges::any_of(titles,[&](const Json& row){return row.value("textMapId","")==title;}))
        return reject();
    Json row=*source;
    row["panel"]=art.panel;
    row["prefab"]=art.prefab;
    row["preview"]=art.preview;
    unsigned highest=0;
    for (const auto& other : banners) {
        if (other.value("prefab","")==art.prefab || other.value("preview","")==art.preview)
            return reject();
        if (other.value("title_id","")==title || other.contains("avatar_cards"))
            return reject();
        highest=std::max(highest,other.at("schedule_id").get<unsigned>());
    }
    if (highest==std::numeric_limits<unsigned>::max()) return reject();
    row["schedule_id"]=highest+1;
    row["title_id"]=title;
    row["avatar_cards"]=aliases;
    row["five_stars"]=row["chronicle_five_stars"]=five;
    row["four_stars"]=four;
    const auto position=source->at("sort").get<unsigned>();
    for (const auto& other : banners)
        if (other.at("sort")==std::numeric_limits<unsigned>::max()) return reject();
    for (auto& other : banners) if (other.at("sort")>position)
        other["sort"]=other.at("sort").get<unsigned>()+1;
    row["sort"]=position+1;
    report["mixed"]={{"id",spec.at("id")},{"faction",faction},{"region",region},{"feature_tags",tags},
        {"background_sprite",art.background},{"artwork_source","sprite_name_convention"},
        {"prefab",row.at("prefab")},{"preview",row.at("preview")},{"gacha_flag",row.at("gacha_flag")},{"title_id",title},
        {"schedule_id",highest+1},{"five_stars",five.size()},{"four_stars",four.size()}};
    banners.insert(source,std::move(row));
}
}

#pragma endregion

#pragma region resources/pattern.hpp
#pragma once

#include <regex>
#include <string>
#include <vector>

namespace astralia::update::catalog {

std::regex compile_pattern(const char* expression, std::regex::flag_type flags = std::regex::ECMAScript);

class SearchPattern {
    std::regex expression_;
    std::vector<std::string> literals_;
public:
    explicit SearchPattern(const char* pattern, std::regex::flag_type flags = std::regex::ECMAScript);
    bool search(const std::string& input, std::smatch& matches) const;
};

}

#pragma endregion

#pragma region resources/projectile_trials.hpp
#pragma once
#include <iostream>
#include "quest_encounters.hpp"
#include "catalog.hpp"

namespace astralia::update::catalog {

template<class Read, class Walk>
void compile_projectile_trials(const fs::path& workspace, const fs::path& out,
        const std::map<unsigned,const Json*>& rows, Read read, Walk walk,
        const std::vector<std::string>& events) {
    Json trials=Json::array();
    const auto& recipes = shared_input(workspace, "groups.json").at("projectile_trials");
    const Json scenes=read("_ExcelBinOutput/SceneExcelConfigData.json");
    for (const auto& spec:recipes) for (const auto& scene:scenes) {
        if (spec.at("kind")!="reverse_projectiles" ||
            scene.value("scriptData","").find(spec.at("scene_script").get<std::string>())==std::string::npos) continue;
        const auto sid=scene.at("id").get<unsigned>();
        const Json points=read("_BinOutput/Scene/Point/scene"+std::to_string(sid)+"_point.json");
        if (!points.contains("points")) continue;
        const auto axis=mirror_axis(points.at("points"));
        if (axis.anchor.empty()) continue;
        Json result={{"schema","astralia.reverse-projectiles/1"},{"scene",sid},{"keys",spec.at("keys")},
                     {"staging",spec.at("staging")},{"roles",Json::object()}};
        result["staging"]["anchor_point"]=std::stoul(axis.anchor);
        const auto& p=points.at("points").at(axis.anchor).at("tranPos");
        result["position"]=Json::array({axis_value(p,"x"),axis_value(p,"y"),axis_value(p,"z")});
        std::map<std::string,std::string> paths;
        for (const auto* path:{"_BinOutput/GadgetPath/GadgetPathData.json","_BinOutput/AbilityPath/AbilityPathData.json"}) {
            const Json index=read(path);
            for (const auto& dict:index) if (dict.is_object())
                for (const auto& [file,names]:dict.items()) {
                    if (!file.starts_with("Data/_BinOutput/") || file.find("..")!=std::string::npos || !names.is_array()) continue;
                    for (const auto& name:names) if (name.is_string())
                        paths.emplace(name.get<std::string>(),file.substr(5)+".json");
                }
        }
        std::map<std::string,Json> files;
        auto get=[&](const std::string& name)->const Json& {
            const auto& file=paths.at(name);
            if (!files.contains(file)) files[file]=read(file);
            return files.at(file);
        };
        std::set<std::string> abilities;
        std::string body;
        bool complete=true;
        for (const auto& [role,suffix]:spec.at("roles").items()) {
            std::vector<unsigned> ids;
            for (const auto& [id,row]:rows)
                if (row->value("jsonName","").ends_with(suffix.get<std::string>())) ids.push_back(id);
            if (ids.size()!=1) {complete=false;break;}
            const auto id=ids.front();
            const auto& row=*rows.at(id);
            const auto name=row.at("jsonName").get<std::string>();
            if(!paths.contains(name)){complete=false;break;}
            const Json& g=get(name).at(name);
            result["roles"][role]=id;
            auto& actor=result["actors"][std::to_string(id)];
            actor["camp"]=row.value("campID",0);
            actor["globals"]=g.value("globalValue",Json::object()).value("initServerGlobalValues",Json::object());
            if(row.at("type")=="Bullet") actor["speed"]=g.at("move").at("speed");
            for (const auto& a:g.value("abilities",Json::array())) {
                const auto ab=a.at("abilityName").get<std::string>();
                actor["abilities"].push_back(ab);
                abilities.insert(ab);
                if(role=="body")body=ab;
            }
        }
        std::set<std::string> dynamic;
        for (auto scope:{"team","avatar"}) {
            for(const auto& suffix:spec.at(scope)){
                std::vector<std::string> matches;
                for (const auto& [name,file]:paths)
                    if (file.starts_with("_BinOutput/Ability/") && name.ends_with(suffix.template get<std::string>())) matches.push_back(name);
                if(matches.size()!=1){complete=false;break;}
                dynamic.insert(matches.front());
                result["dynamic"].push_back(matches.front());
                abilities.insert(matches.front());
            }
            if(std::string_view(scope)=="team")result["team_count"]=dynamic.size();
        }
        if(!complete){continue;}
        for(const auto& name:abilities) if(paths.contains(name)) (void)get(name);
        for(const auto& [file,doc]:files) if(doc.is_array()) for(const auto& row:doc) {
            if(!row.contains("Default"))continue;
            const auto& a=row.at("Default");
            const auto name=a.value("abilityName","");
            if(!abilities.contains(name)) continue;
            if(dynamic.contains(name) && !a.value("isDynamicAbility",false))complete=false;
            if(name==body) {
                for(const auto& mix:a.at("abilityMixins"))
                    for(const auto& [role,modifier]:spec.at("states").items())
                        if(mix.value("modifierName","")==modifier.get<std::string>())result["states"][role]=mix.at("gadgetState");
                result["pulse"]=a.at("modifiers").at(spec.at("states").at("normal").get<std::string>()).at("duration");
            }
            if (!a.contains("modifiers")) continue;
            unsigned index = 0;

            for (const auto& [mod, def] : a.at("modifiers").items()) {
                if (!spec.at("signals").contains(mod)) { ++index;continue; } Json actions = Json::array();
                for (unsigned i = 0; i < events.size(); ++i) {
                    if (!def.contains(events[i])) continue;
                    unsigned counter = 0;
                    walk(def.at(events[i]), 3 + (index << 3) + (i << 9), 15,
                         "/modifiers/"+mod+"/"+events[i], name, counter, actions);
                }
                for (const auto& route : actions) {
                    const auto& op = route.at("definition");
                    const auto type = op.at("$type");
                    if (type == "ServerLuaCall" || type == "ServerLuaTriggerEvent" || type == "LoseHP") {
                        result["callbacks"].push_back({{"ability",name},{"signal",spec.at("signals").at(mod)},{"index",index},
                            {"local",route.at("local_id")},{"event",op.value("sourceName",op.value("funcName","LoseHP"))}});
                    }
                }
                ++index;
            }
        }
        for(const Json& row:read("_ExcelBinOutput/AbilityOverrideExcelConfigData.json")) {
            if(!dynamic.contains(row.value("abilityName","")))continue;
            for(const auto& entry:row.value("abilitySpecialParamConfig",Json::array()))
                for(const auto& [key,param]:spec.at("damage").items())
                    if(entry.value("paramName","")==param.get<std::string>())result["damage"][key]=entry.at("paramValue");
        }
        if(complete && result["states"].size()==3 && result["damage"].size()==2 && !result["callbacks"].empty())
            trials.push_back(std::move(result));
    }
    write_json(out/"projectile-trials.json",trials);
}
}

#pragma endregion

#pragma region resources/quest_dial.hpp
#pragma once
#include "catalog.hpp"
#include <charconv>
#include <set>

namespace astralia::update::catalog {
inline void compile_sky_dials(Json& chains,const fs::path& excel,const fs::path& bin,Json& gaps){
    using Ids=std::set<unsigned>;
    using Names=std::set<std::string>;
    Ids details,tutorials,watchers,gates;
    for(const auto& row:read_json_optional(excel/"TutorialDetailExcelConfigData.json"))
        for(const auto& img:row.value("imageNameList",Json::array()))
            if(img.is_string()&&img.get<std::string>().ends_with("_TimeHoldSwitch2"))details.insert(row.at("id").get<unsigned>());
    if(details.empty())return;
    auto reject=[&](){
        gaps["unresolved_sky_dials"].push_back({{"tutorials",tutorials},{"gates",gates}});
    };
    for(const auto& row:read_json_optional(excel/"TutorialExcelConfigData.json"))
        for(const auto& id:row.value("detailIdList",Json::array()))
            if(details.contains(id.get<unsigned>()))tutorials.insert(row.at("id").get<unsigned>());
    for(const auto& row:read_json_optional(excel/"PushTipsConfigData.json"))
        if(tutorials.contains(row.value("tutorialId",0u)))watchers.insert(row.value("watcherId",0u));
    for(const auto& row:read_json_optional(excel/"GlobalWatcherConfigData.json")){
        if(!watchers.contains(row.value("id",0u)))continue;
        auto cfg=row.value("triggerConfig",Json::object());
        if(cfg.value("triggerType","")!="TRIGGER_FINISH_QUEST_OR")continue;
        for(const auto& arg:cfg.value("paramList",Json::array()))if(arg.is_string()){
            const auto text=arg.get<std::string>();
            unsigned n=0;
            auto [end,err]=std::from_chars(text.data(),text.data()+text.size(),n);
            if(err==std::errc{}&&end==text.data()+text.size()&&n)gates.insert(n);
        }
    }
    if(gates.empty())return reject();
    auto lookup=[&](const Json& index,const std::string& prefix,const std::string& name){
        std::set<fs::path> files;
        for(const auto& table:index)if(table.is_object())for(const auto& [key,items]:table.items())
            if(key.starts_with(prefix)&&key.find("..")==std::string::npos&&items.is_array()&&
                std::find(items.begin(),items.end(),name)!=items.end())files.insert(bin.parent_path().parent_path()/(key+".json"));
        return files;
    };
    const auto gadget_paths=read_json_optional(bin/"GadgetPath/GadgetPathData.json");
    const auto ability_paths=read_json_optional(bin/"AbilityPath/AbilityPathData.json");
    const auto models=read_json_optional(excel/"GadgetExcelConfigData.json");
    auto walk=[](auto&& self,const Json& node,auto visit)->void{
        if(node.is_object())visit(node);
        if(node.is_structured())for(const auto& child:node)self(self,child,visit);
    };
    Json parts=Json::array();
    std::string channel;
    int target=0,close=0;
    for(const auto suffix:{"_DualPocketWatch_Controller","_Watch_SkyBox","_Ani_Prop_ControlDevice"}){
        const bool controller=parts.empty();
        std::map<unsigned,std::string> ids;
        for(const auto& row:models){
            auto name=row.value("jsonName","");
            if(name.ends_with(suffix)&&row.value("isInteractive",false)==controller)ids.emplace(row.at("id").get<unsigned>(),name);
        }
        if(ids.size()!=1)return reject();
        const auto& [id,name]=*ids.begin();
        auto files=lookup(gadget_paths,"Data/_BinOutput/Gadget/",name);
        if(files.size()!=1)return reject();
        auto cfg=read_json_optional(*files.begin());
        if(!cfg.contains(name))return reject();
        const auto& model=cfg.at(name);
        auto globals=model.value("globalValue",Json::object()).value("initServerGlobalValues",Json::object());
        Names required,channels;
        std::set<fs::path> sources;
        for(const auto& a:model.value("abilities",Json::array())){
            auto ability=a.value("abilityName","");
            required.insert(ability);
            auto paths=lookup(ability_paths,"Data/_BinOutput/Ability/",ability);
            if(paths.size()==1)sources.insert(*paths.begin());
        }
        std::map<std::string,Ids> states;
        std::set<std::pair<std::string,float>> modes;
        for(const auto& src:sources)for(const auto& row:read_json_optional(src)){
            if(!row.contains("Default"))continue;
            const auto& a=row.at("Default");
            if(!required.contains(a.value("abilityName","")))continue;
            walk(walk,a,[&](const Json& op){
                auto type=op.value("$type","");
                if(op.contains("sgvIDKey"))channels.insert(op.at("sgvIDKey").get<std::string>());
                if(type=="AttachToGadgetStateMutexMixin"&&op.contains("modifierNames")&&op.contains("gadgetStates")&&
                    op.at("modifierNames").size()==op.at("gadgetStates").size()){
                    for(size_t i=0;i<op.at("modifierNames").size();++i)
                        for(const auto& m:op.at("modifierNames").at(i))states[m.get<std::string>()].insert(op.at("gadgetStates").at(i).get<unsigned>());
                }
                if(!controller)return;
                if(type=="PushInterActionByConfigPath"&&op.value("text","").ends_with("_SkyboxControl"))
                    for(const auto& p:op.value("predicates",Json::array()))
                        if(p.value("$type","")=="ByTargetGlobalValue"&&p.contains("value"))
                            modes.emplace(p.at("key").get<std::string>(),p.at("value").get<float>());
                if(type=="ServerLuaCall"&&op.value("paramNum",0)==1){
                    auto func=op.value("funcName","");
                    if(func.ends_with("_NotifyReachTarget")&&op.contains("param1")&&op.at("param1").is_string())
                        target=globals.value("SGV_DPW_CurrentTargetIndex",0);
                    if(func.ends_with("_NotifyClosePage"))close=op.value("param1",0);
                }
            });
        }
        if(channels.size()!=1||!globals.contains(*channels.begin())||(!channel.empty()&&channel!=*channels.begin()))
            return reject();
        channel=*channels.begin();
        if(controller){
            if(modes.size()!=1||!globals.contains(modes.begin()->first)||target<=0||target==close||
                globals.value("SGV_DPW_Target_"+std::to_string(target),-1.f)<0 ||
                model.value("uiInteract",Json::object()).value("onTouch","")!="WidgetMPSupport")
                return reject();
            globals[modes.begin()->first]=modes.begin()->second;
        }
        auto start=controller?"TimeBack_UI_OnActive":"OnTimeControlState";
        auto finish=controller?"TimeBack_UI_OnGrpClosePage_KeepProgress":(states.contains("OnCompletedState")?"OnCompletedState":"OnCompleteState");
        if(states[start].size()!=1||states[finish].size()!=1)return reject();
        parts.push_back({{"model",id},{"state",*states[start].begin()},{"finish",*states[finish].begin()},{"globals",globals}});
    }
    for(auto gate:gates){
        std::vector<std::pair<Json*,unsigned>> matches;
        for(auto& chain:chains){
            bool after=false;
            for(size_t i=0;i+1<chain.size();++i){
                auto& step=chain.at(i);
                if(step.value("sub",0u)==gate){after=true;continue;}
                if(!after||!step.contains("guidePosition")||!step.contains("guideRotation"))continue;
                const auto& next=chain.at(i+1);
                auto conditions=step.value("conditions",Json::array());
                auto notify=next.value("notify",Json::array());
                if(conditions.size()!=1||conditions[0][0]!="QUEST_CONTENT_LUA_NOTIFY"||
                    conditions[0][4]!="Q"+step.at("sub").dump()||!next.contains("guidePosition")||
                    next.at("guidePosition")!=step.at("guidePosition")||notify.size()!=1||
                    notify[0][0]!=step.at("guideScene"))continue;
                matches.emplace_back(&step,notify[0][1].get<unsigned>());
            }
        }
        if(matches.size()!=1){reject();continue;}
        auto [step,group]=matches.front();
        auto scene=step->at("guideScene").get<unsigned>();
        auto dir=bin/"LevelDesign/Gadgets";
        Ids instances;
        if(fs::is_directory(dir))for(const auto& file:fs::directory_iterator(dir)){
            if(!file.path().filename().string().starts_with("scene"+std::to_string(scene)+"_block"))continue;
            auto block=read_json_optional(file.path());
            if(!block.contains("gadgets"))continue;
            for(const auto& g:block.at("gadgets"))if(g.value("groupId",0u)==group && g.value("mapInstId",0u))
                instances.insert(g.at("mapInstId").get<unsigned>());
        }
        if(instances.size()!=1||!step->value("devices",Json::array()).empty()||!step->value("gadgets",Json::array()).empty()){
            reject();continue;
        }
        auto config=*instances.begin();
        auto components=parts;
        for(auto& part:components){
            part["globals"][channel]=config;
            Json device=Json::array({part.at("model"),scene});
            for(auto key:{"guidePosition","guideRotation"})for(auto& v:step->at(key))device.push_back(v);
            (*step)["devices"].push_back(device);
        }
        (*step)["skyDial"]={{"group",group},{"config",config},{"target",target},{"close",close},{"parts",components}};
        gaps["sky_dials"].push_back({{"sub",step->at("sub")},{"tutorials",tutorials},{"gate",gate},{"group",group},
            {"source","inferred assembly at quest guide; target from controller defaults, no group script"}});
    }
}
}

#pragma endregion

#pragma region resources/quest_encounters.hpp
#pragma once
#include "../profile_json.hpp"
#include <cmath>
#include <limits>
namespace astralia::update::catalog {

struct MirrorAxis { std::string entry, anchor; };
inline MirrorAxis mirror_axis(const Json& points) {
    std::vector<std::string> mirrors;
    const Json* portal=nullptr;
    for (const auto& [key,p] : points.items()) {
        if (!p.contains("tranPos")) continue;
        if (p.value("type","")=="PORTAL") {
            if (portal) return {};
            portal=&p;
        }
        if (std::find(p.begin(),p.end(),"Mirror")!=p.end()) mirrors.push_back(key);
    }
    if (!portal || mirrors.size()<2) return {};
    const auto nearest=[&](const Json& from, bool forward){
        std::string found;
        const auto& p=from.at("tranPos");
        const auto yaw=axis_value(from.value("tranRot",Json::object()),"y")*std::acos(-1.)/180.;
        double best=std::numeric_limits<double>::max();
        for(const auto& key:mirrors) {
            const auto& to=points.at(key).at("tranPos");
            double x=axis_value(to,"x")-axis_value(p,"x"),z=axis_value(to,"z")-axis_value(p,"z");
            if (forward && x*std::sin(yaw)+z*std::cos(yaw)<=0) continue;
            const double dist=x*x+z*z;
            if(dist==best) found.clear();
            if(dist<best) {best=dist; found=key;}
        }
        return found;
    };
    auto entry=nearest(*portal,false);
    if (entry.empty()) return {};

    const auto& at=points.at(entry).at("tranPos");
    std::erase_if(mirrors,[&](const auto& key){
        const auto& obj=points.at(key);
        const auto& pos=obj.at("tranPos");
        const auto size=obj.value("size",Json::object());
        return std::abs(axis_value(at,"x")-axis_value(pos,"x"))<=axis_value(size,"x") &&
               std::abs(axis_value(at,"z")-axis_value(pos,"z"))<=axis_value(size,"z");
    });
    return {entry,nearest(points.at(entry),true)};
}
}

#pragma endregion

#pragma region resources/quest_groups.hpp
#pragma once
#include "catalog.hpp"
#include "pattern.hpp"
#include "quest_state.hpp"
#include <cmath>
#include <set>
namespace astralia::update::catalog {
inline const std::regex& group_gadget_pattern(){
    static const auto gadget_entry_re = compile_pattern(
        R"re(\{\s*config_id\s*=\s*(\d+)\s*,\s*gadget_id\s*=\s*(\d+)\s*,\s*pos\s*=\s*\{\s*x\s*=\s*([-+0-9.eE]+)\s*,\s*y\s*=\s*([-+0-9.eE]+)\s*,\s*z\s*=\s*([-+0-9.eE]+)\s*\}\s*,\s*rot\s*=\s*\{\s*x\s*=\s*([-+0-9.eE]+)\s*,\s*y\s*=\s*([-+0-9.eE]+)\s*,\s*z\s*=\s*([-+0-9.eE]+)\s*\})re");
    return gadget_entry_re;
}
inline const std::regex& group_monster_pattern(){
    static const auto monster_entry_re = compile_pattern(
        R"re(\{\s*config_id\s*=\s*(\d+)\s*,\s*monster_id\s*=\s*(\d+)\s*,\s*pos\s*=\s*\{\s*x\s*=\s*([-+0-9.eE]+)\s*,\s*y\s*=\s*([-+0-9.eE]+)\s*,\s*z\s*=\s*([-+0-9.eE]+)\s*\}\s*,\s*rot\s*=\s*\{\s*x\s*=\s*([-+0-9.eE]+)\s*,\s*y\s*=\s*([-+0-9.eE]+)\s*,\s*z\s*=\s*([-+0-9.eE]+)\s*\}\s*,\s*level\s*=\s*(\d+))re");
    return monster_entry_re;
}

inline void bind_retained_devices(Json& steps,const std::string& script,Json& gaps){
    struct Placement {unsigned sub;std::string alias;Json row;};
    std::map<unsigned,Placement> live;
    auto callback=[&](const char* event,unsigned sub){
        auto at=script.find(std::string(":OnSub")+event+std::to_string(sub)+"(");
        return at==std::string::npos?std::string{}:script.substr(at,script.find("\nfunction ",at)-at);
    };
    auto remove=[&](const std::string& code){
        std::erase_if(live,[&](const auto& item){
            return code.find(":UnSpawn(Gadgets."+item.second.alias+".alias)")!=std::string::npos;
        });
    };
    for(auto& step:steps){
        const unsigned sub=step.at("sub");
        const auto start=callback("Start",sub);
        remove(start);
        if(step.contains("deviceAliases")){
            for(const auto& pair:step.at("deviceAliases")){
                auto model=pair[0].get<unsigned>();
                live.erase(model);
                const auto& devices=step.at("devices");
                auto same=[&](const Json& row){return row[0]==model;};
                if(std::count_if(devices.begin(),devices.end(),same)!=1)continue;
                auto alias=pair[1].get<std::string>();
                for(auto key:{alias,alias+"Data"}){
                    if(start.find("SpawnGadget(quest, Gadgets."+key+".id,")==std::string::npos)continue;
                    live[model]={sub,key,*std::find_if(devices.begin(),devices.end(),same)};
                }
            }
            step.erase("deviceAliases");
        }
        if(!step.contains("devices")&&!step.contains("gadgets")&&step.contains("conditions")&&step.at("conditions").size()==1){
            const auto& c=step.at("conditions")[0];
            auto id=c[2].get<unsigned>();
            if(c[0]=="QUEST_CONTENT_INTERACT_GADGET"&&live.contains(id)){
                const auto& source=live.at(id);
                const auto scene=source.row[1].get<unsigned>();
                if(!step.value("guideScene",0u)||step.at("guideScene")==scene){
                    step["guideScene"]=scene;
                    step["devices"]=Json::array({source.row});
                    gaps["retained_devices"].push_back({{"sub",sub},{"from",source.sub},{"model",id}});
                }
            }
        }
        remove(callback("Finish",sub));
    }
}

struct QuestGroups {
    StateBindings bindings;
    using Index=std::map<unsigned,std::map<unsigned,std::set<unsigned>>>;
    fs::path data;
    Json reference;
    std::string script(const fs::path& path, bool current, unsigned scene, unsigned group) const {
        if (!current) {
            const auto key = std::to_string(scene);
            return reference.contains(key) ? reference.at(key).value(std::to_string(group), "") : "";
        }
        ProfileInput input(path);
        if (!input || fs::file_size(path) > 512 * 1024) return {};
        return read_profile_bytes(input, path);
    }
    Index mobs,props;
    std::set<unsigned> known;
    struct Device {unsigned scene,group,config;bool current;Json row;};
    std::map<unsigned,std::vector<Device>> devices;
    std::map<unsigned,std::set<unsigned>> scenes;
    static void index(Index& out,const fs::path& dir){
        if(!fs::is_directory(dir))return;
        for(const auto& file:fs::directory_iterator(dir)){
            unsigned scene=0;
            if(file.path().extension()!=".json"||
               std::sscanf(file.path().filename().string().c_str(),"scene%u_",&scene)!=1||!scene)continue;
            const auto doc=read_json_optional(file.path());
            if(doc.is_object()&&doc.value("sceneId",scene)!=scene)continue;
            for(const auto& rows:doc)if(rows.is_array())for(const auto& v:rows){
                if(!v.is_object())continue;
                auto g=v.value("groupId",0u),id=v.value("mapInstId",0u);
                if(g&&id)out[g][scene].insert(id);
            }
        }
    }
    QuestGroups(const fs::path& dir,const fs::path& workspace,std::map<std::string,unsigned> states):data(dir){
        bindings.names=std::move(states);
        reference = shared_input(workspace, "groups.json").at("quest");
        auto levels=data/"_BinOutput/LevelDesign";
        index(mobs,levels/"Monsters");index(props,levels/"Gadgets");
        std::set<std::pair<unsigned,unsigned>> sources;
        for (const auto& [scene_key,groups] : reference.items()) {
            const unsigned scene=std::stoul(scene_key);
            for (const auto& [group_key,body] : groups.items()) {
                const unsigned group=std::stoul(group_key);
                if (!body.is_string()) continue;
                scenes[group].insert(scene);
                sources.emplace(scene,group);
            }
        }
        const auto root=lua_scene_directory(data,0).parent_path();
        if(fs::is_directory(root)){
            for(const auto& file:fs::recursive_directory_iterator(root)){
                unsigned scene=0,group=0;
                if(file.path().extension()!=".lua"||!file.is_regular_file()||file.is_symlink()||
                    std::sscanf(file.path().filename().string().c_str(),"scene%u_group%u.lua",&scene,&group)!=2||
                    file.path().parent_path().filename()!=std::to_string(scene))continue;
                scenes[group].insert(scene);
                sources.emplace(scene,group);
            }
        }
        for(auto [scene,group]:sources){
            auto name="scene"+std::to_string(scene)+"_group"+std::to_string(group)+".lua";
            auto path=lua_scene_directory(data,scene)/name;
            const bool current=fs::is_regular_file(path);
            auto text=script(path,current,scene,group);
            if(text.empty()||text.size()>512*1024)continue;
            static const auto header=compile_pattern(R"(\bgroup_id\s*=\s*(\d+))");
            std::smatch m;
            if(!std::regex_search(text,m,header)||std::stoul(m[1])!=group)continue;
            bindings.options(group,text);
            for(std::sregex_iterator it(text.begin(),text.end(),group_gadget_pattern()),end;it!=end;++it){
                unsigned cfg=std::stoul(it->str(1)),model=std::stoul(it->str(2));
                Json row=Json::array({model,scene});
                for(int i=3;i<=8;++i)row.push_back(std::stof(it->str(i)));
                const auto after=it->position()+it->length();
                bindings.add(group,cfg,scene,model,row,text.substr(after,text.find_first_of("}\n",after)-after));
                devices[model].push_back({scene,group,cfg,current,std::move(row)});
            }
        }
    }
    void bind_devices(Json& s,Json& gaps,const std::set<unsigned>& valid)const{
        std::set<unsigned> links,targets;
        if(auto group=s.value("guideGroup",0u))links.insert(group);
        for(auto k:{"suites","notify"})if(s.contains(k))for(const auto& pair:s.at(k))links.insert(pair[1].get<unsigned>());
        for(const auto& c:s.at("conditions"))if(c[0]=="QUEST_CONTENT_INTERACT_GADGET" && c[3]==1)
            targets.insert(c[2].get<unsigned>());

        if(s.contains("devices"))for(const auto& row:s.at("devices"))targets.erase(row[0].get<unsigned>());
        if(s.contains("gadgets"))for(const auto& row:s.at("gadgets"))targets.erase(row[1].get<unsigned>());
        if(targets.empty())return;
        unsigned scene=s.value("guideScene",0u);
        Json rows=Json::array(),bindings=Json::array();
        for(auto target:targets){
            if(!valid.contains(target)||!devices.contains(target))return;
            std::vector<const Device*> candidates,explicit_matches;
            for(const auto& d:devices.at(target)){
                if(scene&&d.scene!=scene)continue;

                if(props.contains(d.group)&&(!props.at(d.group).contains(d.scene)||
                   (!links.contains(d.group)&&!props.at(d.group).at(d.scene).contains(d.config))))continue;
                candidates.push_back(&d);
                if(links.contains(d.group))explicit_matches.push_back(&d);
            }
            if(!explicit_matches.empty())candidates=explicit_matches;
            if(candidates.size()!=1){
                gaps["unresolved_placements"].push_back({{"sub",s.at("sub")},{"device",target},{"candidates",candidates.size()}});
                return;
            }
            const auto& d=*candidates.front();
            scene=d.scene;
            rows.push_back(d.row);
            bindings.push_back({{"sub",s.at("sub")},{"group",d.group},{"config",d.config},{"count",1},
                {"source",d.current?"current":"shared"},{"kind","device"}});
        }
        s["guideScene"]=scene;
        for(auto& row:rows)s["devices"].push_back(std::move(row));
        for(auto& b:bindings)gaps["resolved_placements"].push_back(b);
    }
    static std::set<unsigned> single_suite(const std::string& text,unsigned selected=0){
        static const auto list=compile_pattern(R"(\bmonsters\s*=\s*\{([0-9, \t\r\n]*)\})");
        static const auto number=compile_pattern("[0-9]+");
        std::set<std::set<unsigned>> sets;
        static const auto start=compile_pattern(R"(\bsuites\s*=\s*\{)");
        std::smatch m;
        if(selected&&!std::regex_search(text,m,start))return {};
        unsigned index=0;
        auto begin=selected?m[0].second:text.begin();
        for(std::sregex_iterator it(begin,text.end(),list),end;it!=end;++it){
            auto line=it->str(1);
            std::set<unsigned> members;
            for(std::sregex_iterator n(line.begin(),line.end(),number);n!=end;++n)members.insert(std::stoul(n->str()));
            if(selected && ++index==selected)return members;
            if(!members.empty())sets.insert(members);
        }
        if(selected)return {};
        return sets.size()==1?*sets.begin():std::set<unsigned>{};
    }
    using ActiveSuites=std::map<std::pair<unsigned,unsigned>,unsigned>;
    void apply(Json& s,Json& gaps,const std::set<unsigned>& gadgets,const ActiveSuites& active)const{
        if(!s.contains("conditions"))return;
        bind_devices(s,gaps,gadgets);
        bindings.apply(s,gaps,gadgets);
        if(s.at("conditions").size()!=1)return;
        const auto& c=s.at("conditions")[0];
        if(c[0]!="QUEST_CONTENT_CLEAR_GROUP_MONSTER"||s.contains("enemies")||c[3]!=1)return;
        const auto g=c[2].get<unsigned>();
        auto reject=[&](){
            gaps["unresolved_placements"].push_back({{"sub",s.at("sub")},{"group",g}});
        };
        if(!scenes.contains(g)||scenes.at(g).size()!=1)return reject();
        auto scene=*scenes.at(g).begin();
        if(s.value("guideScene",scene)!=scene)return reject();
        auto name="scene"+std::to_string(scene)+"_group"+std::to_string(g)+".lua";
        auto path=lua_scene_directory(data,scene)/name;
        const bool current=fs::is_regular_file(path);
        try{
            auto text=script(path,current,scene,g);
            if(text.empty()||text.size()>512*1024)return reject();
            static const auto header=compile_pattern(R"(\bgroup_id\s*=\s*(\d+))");
            std::smatch m;
            if(!std::regex_search(text,m,header)||std::stoul(m[1])!=g)return reject();
            auto prior=active.find({scene,g});
            const unsigned suite=prior==active.end()?0:prior->second;
            auto members=single_suite(text,suite);
            if(suite&&members.empty())return reject();
            if(members.empty())return reject();
            Json rows=Json::array(),levels=Json::array();
            std::set<unsigned> found,selected;
            const auto& re=group_monster_pattern();
            for(std::sregex_iterator it(text.begin(),text.end(),re),end;it!=end;++it){
                unsigned cfg=std::stoul(it->str(1)),model=std::stoul(it->str(2));
                if(!found.insert(cfg).second)return reject();
                if(!members.contains(cfg))continue;
                if(!known.contains(model))return reject();
                selected.insert(cfg);
                Json row=Json::array({model,scene});
                for(int i=3;i<=8;++i){
                    auto v=std::stof(it->str(i));
                    if(!std::isfinite(v))return reject();
                    row.push_back(v);
                }
                rows.push_back(row);
                levels.push_back(std::stoul(it->str(9)));
            }
            if(selected!=members)return reject();
            if(mobs.contains(g)){
                if(!mobs.at(g).contains(scene))return reject();
                const auto& ids=mobs.at(g).at(scene);

                if(ids!=found && (!suite || !std::ranges::includes(ids,selected) ||
                                  !std::ranges::includes(found,ids)))
                    return reject();
            }
            s["enemies"]=std::move(rows);s["enemyLevels"]=std::move(levels);s["boundGroup"]=g;
            s["guideScene"]=scene;
            gaps["resolved_placements"].push_back({{"sub",s.at("sub")},{"group",g},{"count",selected.size()},
                {"source",current?"current":"shared"},{"kind","monsters"},{"selectedSuite",suite}});
        }catch(const std::exception& e){reject();}
    }
};
}

#pragma endregion

#pragma region resources/quest_interactions.hpp
#pragma once
#include "catalog.hpp"
#include <algorithm>
#include <cmath>
#include <map>
namespace astralia::update::catalog {

struct QuestPrompts {
    std::set<unsigned> points,known;
    unsigned inspect{};
    QuestPrompts(const fs::path& excel,const ProfileText& jp){
        for(const auto& g:read_json_optional(excel/"GadgetExcelConfigData.json")){
            const auto id=g.value("id",0u);
            if(!id)continue;
            known.insert(id);
            if(g.value("type","")!="QuestGadget" || !g.value("isInteractive",false) ||
               g.value("jsonName","")!="SceneObj_Quest_Interact_Point_01")continue;
            points.insert(id);
            if(jp.by_hash(g.value("interactNameTextMapHash",0ULL))=="調べる" &&
               (!inspect || id<inspect))inspect=id;
        }
    }
    void apply(Json& step,Json& gaps) const {
        std::set<unsigned> targets;
        if(step.contains("conditions"))for(const auto& c:step.at("conditions"))
            if(c[0]=="QUEST_CONTENT_INTERACT_GADGET" && c[2]>0)targets.insert(c[2].get<unsigned>());
        if(step.contains("questLock") && step.contains("devices")){
            const auto& lock=step.at("questLock");
            if(step.at("sub")==lock.at("pickup")||step.at("sub")==lock.at("unlock"))
                targets.insert(step.at("devices")[0][0].get<unsigned>());
        }
        for(auto target:targets){
            bool bound=false;
            const bool invisible=points.contains(target);
            const auto display=invisible?target:inspect;
            if(!display || !known.contains(target))continue;
            if(step.contains("devices"))for(unsigned i=0;i<step.at("devices").size();++i){
                if(step.at("devices")[i][0]!=target)continue;
                step["interactionPoints"].push_back(Json::array({i,display,invisible}));
                bound=true;
            }
            if(bound)continue;
            if(targets.size()!=1 || !step.contains("guidePosition") || !step.value("guideScene",0u)
                ||step.contains("gadgets")||step.contains("suites")){
                gaps["missing_interaction_positions"].push_back(step.at("sub"));
                continue;
            }
            const auto& p=step.at("guidePosition");
            auto& devices=step["devices"];
            step["interactionPoints"].push_back(Json::array({devices.size(),display,true}));
            devices.push_back(Json::array({target,step.at("guideScene"),p[0],p[1],p[2],0,0,0}));
            gaps["guide_interactions"].push_back(step.at("sub"));
        }
        if(step.contains("interactionPoints"))gaps["interaction_steps"].push_back(step.at("sub"));
    }
};

struct QuestLock {
    unsigned item{}, action{}, opened{}, door{}, pickup{}, use{};
    std::string search, destination, enter;
    void apply(Json& steps,const std::map<unsigned,std::string>& objectives,Json& gaps) const {
        auto matches=[&](const Json& step,const std::string& label){
            auto it=objectives.find(step.at("sub").get<unsigned>());
            return it!=objectives.end() && it->second==label;
        };
        auto bare=[](const Json& s) {
            return s.contains("conditions") && s.at("conditions").size()==1 &&
                s.at("conditions")[0][0]=="QUEST_CONTENT_LUA_NOTIFY" &&
                !s.contains("devices") && !s.contains("gadgets") && !s.contains("enemies") &&
                !s.contains("suites") && s.contains("guidePosition");
        };
        for(std::size_t i=1;i+3<steps.size();++i) {
            const auto& find=steps[i]; const auto& talk=steps[i+1];
            const auto& go=steps[i+2]; const auto& inside=steps[i+3];
            if(!bare(find)||!bare(go)||!matches(find,search)||!matches(talk,search)||
               !matches(go,destination)||!matches(inside,enter)||!talk.contains("talkAnchor")||
               !go.contains("guideRotation")||!inside.contains("guidePosition")||
               go.at("guidePosition")!=inside.at("guidePosition")||
               !steps[i-1].contains("notify")||!talk.contains("notify"))continue;
            auto scene=find.value("guideScene",0u);
            if(!scene||talk.at("talkAnchor").at("scene")!=scene||go.value("guideScene",0u)!=scene||
               inside.value("guideScene",0u)!=scene)continue;
            double d=0;
            for(int a=0;a<3;++a) d+=std::pow(find.at("guidePosition")[a].get<double>()-
                talk.at("talkAnchor").at("position")[a].get<double>(),2);
            if(d>std::pow(find.value("guideRange",0u),2))continue;
            Json lock={{"item",item},{"action",action},{"opened",opened},{"door",door},
                {"scene",scene},{"position",go.at("guidePosition")},{"rotation",go.at("guideRotation")},
                {"pickup",find.at("sub")},{"unlock",go.at("sub")}};
            auto add=[&](Json& step,unsigned id){
                const auto p=step.at("guidePosition");
                step["devices"]=Json::array({Json::array({id,scene,p[0],p[1],p[2],0,0,0})});
                step.erase("approachTalk"); step.erase("approachEvidence");
            };
            add(steps[i],pickup); add(steps[i+2],use);
            for(auto& step:steps) {
                if(step.value("guideScene",0u)==scene ||
                   (step.contains("talkAnchor")&&step.at("talkAnchor").at("scene")==scene))step["questLock"]=lock;
            }
            gaps["inferred_locks"].push_back(lock);
            if(!door)gaps["unresolved_lock_models"].push_back(action);
            return;
        }
    }
};
inline std::vector<QuestLock> quest_locks(const Json& recipes,const fs::path& excel,const Json& materials,
                                         const ProfileText& chs,const ProfileText& medium,const ProfileText& jp) {
    std::vector<QuestLock> result;
    const auto gadgets=read_json_optional(excel/"GadgetExcelConfigData.json");
    const auto actions=read_json_optional(excel/"GadgetInteractExcelConfigData.json");
    for(const auto& spec:recipes) {
        QuestLock l;
        unsigned links=0;
        for(const auto& g:gadgets) {
            auto name=g.value("jsonName","");
            if(name!="SceneObj_Quest_Interact_Point_01"||!g.value("isInteractive",false)||
               g.value("type","")!="QuestGadget")continue;
            auto label=jp.by_hash(g.value("interactNameTextMapHash",0ULL));
            auto id=g.value("id",0u);
            if(label=="拾う" && (!l.pickup||id<l.pickup))l.pickup=id;
            if(label=="調べる" && (!l.use||id<l.use))l.use=id;
        }
        for(const auto& a:actions) {
            if(a.value("actionType","")!="INTERACT_ACTION_STATE" || !a.contains("costItems"))continue;
            const auto label=chs.by_hash(a.value("uiDescTextMapHash",0ULL));
            if(!label||!label->ends_with(spec.at("actionText").get<std::string>()))continue;
            for(const auto& cost:a.at("costItems")) {
                if(cost.value("count",0u)!=1)continue;
                for(const auto& m:materials) {
                    if(m.value("id",0u)!=cost.value("id",0u)||m.value("materialType","")!="MATERIAL_QUEST")continue;
                    const auto desc=medium.by_hash(m.value("descTextMapHash",0ULL));
                    if(!desc||desc->find(spec.at("materialHint").get<std::string>())==std::string_view::npos)continue;
                    l.item=m.at("id");l.action=a.at("interactId");l.opened=a.at("param1");++links;
                }
            }
        }
        if(links!=1||!l.pickup||!l.use)continue;
        l.search=spec.at("search");l.destination=spec.at("destination");l.enter=spec.at("enter");
        result.push_back(l);
    }
    return result;
}
}

#pragma endregion

#pragma region resources/quest_playback.hpp
#pragma once
#include "catalog.hpp"
#include <cmath>
#include <set>
#include <charconv>
namespace astralia::update::catalog {

inline std::map<unsigned,Json> dialogue_casts(const fs::path& dir,const std::set<unsigned>& wanted,Json& gaps,
                                              std::map<unsigned,unsigned>& fades){
    std::map<unsigned,Json> result;
    if(!fs::is_directory(dir)||wanted.empty())return result;
    for(const auto& entry:fs::directory_iterator(dir)){
        if(!entry.path().filename().string().starts_with("QuestDialogue")||entry.path().extension()!=".json")continue;
        std::ifstream file(entry.path());
        for(std::string line;std::getline(file,line);){
            if(line.find("\"actors\"")==std::string::npos || line.find("\"DIALOG\"")==std::string::npos)continue;
            std::set<unsigned> hits;
            for(size_t at=0;(at=line.find(':',at))!=std::string::npos;){
                ++at;
                unsigned value=0;
                while(at<line.size() && line[at]==' ')++at;
                auto [end,ec]=std::from_chars(line.data()+at,line.data()+line.size(),value);
                if(ec==std::errc{}&&end!=line.data()+line.size()&&(*end==','||*end=='}')&&wanted.contains(value))
                    hits.insert(value);
            }
            if(hits.empty())continue;
            auto start=line.find('{'),last=line.rfind('}');
            if(start==std::string::npos||last==std::string::npos)continue;
            auto data=Json::parse(line.substr(start,last-start+1),nullptr,false);
            if(!data.contains("actors")||!data.at("actors").is_array())continue;
            auto visit=[&](auto&& self,const Json& a)->void{
                if(a.is_object() && a.value("_type","")=="DIALOG"){
                    for(const auto& [key,id]:a.items())if(!key.starts_with("_")&&id.is_number_unsigned()&&hits.contains(id.get<unsigned>())){
                        auto [it,added]=result.try_emplace(id.get<unsigned>(),data.at("actors"));
                        if(!added)fades.erase(id.get<unsigned>());
                        if(added && data.contains("group") && data.at("group").is_array() && !data.at("group").empty()){
                            std::vector<double> times;
                            for(const auto& op:data.at("group").back()){
                                if(!op.is_object()||op.value("_type","")!="SIMPLE_BLACK_SCREEN")continue;
                                double total=op.value("_durationToBlack",0.)+op.value("_durationKeepBlack",0.)+op.value("_durationFromBlack",0.);
                                if(total>0 && std::isfinite(total))times.push_back(total);
                            }
                            if(times.size()==1)fades[id.get<unsigned>()]=std::ceil(1000*times.front());
                        }
                        if(!added&&it->second!=data.at("actors")){
                            it->second=nullptr;
                            gaps["ambiguous_dialogue_casts"].push_back(id);
                        }
                    }
                }else if(a.is_structured())for(const auto& v:a)self(self,v);
            };
            visit(visit,data);
        }
    }
    return result;
}

struct QuestPlayback {
    std::map<unsigned,unsigned> openings;
    static bool usm(const Json& def){
        if(def.value("type","")!="VIDEO" || !def.contains("videoConfig"))return false;
        const auto& video=def.at("videoConfig");
        return video.value("videoName","").ends_with(".usm")||video.value("videoNameOther","").ends_with(".usm");
    }
    static bool number(const std::string& line,unsigned id){
        auto key=":"+std::to_string(id);
        for(auto at=line.find(key);at!=std::string::npos;at=line.find(key,at+1)){
            auto end=at+key.size();
            if(end<line.size()&&(line[end]==','||line[end]=='}'))return true;
        }
        return false;
    }
    static bool owns(const std::string& line,unsigned dialog,unsigned cut){
        if(!number(line,dialog))return false;
        for(auto pos=line.find("\"CUTSCENE\"");pos!=std::string::npos;pos=line.find("\"CUTSCENE\"",pos+1)){

            auto begin=pos;
            unsigned depth=0;
            while(begin){
                char c=line[--begin];
                if(c=='}')++depth;
                if(c=='{'){if(!depth)break;--depth;}
            }
            auto action=Json::parse(line.substr(begin,line.find('}',pos)-begin+1),nullptr,false);
            if(action.is_object()&&action.value("_type","")=="CUTSCENE")
                for(const auto& [name,v]:action.items())
                    if(!name.starts_with("_")&&v.is_number_unsigned()&&v==cut)return true;
        }
        return false;
    }
    void apply(Json& chains,const fs::path& bin,Json& gaps)const{
        std::map<unsigned,Json*> pending;
        for(auto& steps:chains)for(auto& step:steps)if(auto cut=step.value("transitionCutscene",0u)){
            auto source=read_json_optional(bin/"Cutscene"/(std::to_string(cut)+".json"));
            if(source.contains("normal")){
                const auto& def=source.at("normal");
                if(usm(def)){
                        step["skipUsm"]=true;
                        gaps["skipped_usm_transitions"].push_back(cut);
                        continue;
                }
            }
            if(openings.contains(cut))pending[cut]=&step;
        }
        if(!fs::is_directory(bin/"InterAction"))return;
        for(const auto& entry:fs::directory_iterator(bin/"InterAction")){
            if(pending.empty())break;
            if(!entry.path().filename().string().starts_with("QuestDialogue")||entry.path().extension()!=".json")continue;
            std::ifstream file(entry.path());
            for(std::string line;!pending.empty()&&std::getline(file,line);){
                if(line.find("\"CUTSCENE\"")==std::string::npos)continue;
                for(auto it=pending.begin();it!=pending.end();){
                    const auto cut=it->first;
                    if(!owns(line,openings.at(cut),cut)){++it;continue;}
                    (*it->second)["dialogueOwnsCut"]=true;
                    gaps["native_dialogue_cuts"].push_back({{"dialog",openings.at(cut)},{"cut",cut}});
                    it=pending.erase(it);
                }
            }
        }
    }
};
inline void compile_signal_links(Json& step,const Json& original,Json& gaps){
    if(!step.contains("conditions"))return;
    const auto& conditions=step.at("conditions");
    const auto id=step.at("sub").get<unsigned>();
    const auto key="Q"+std::to_string(id);
    if(conditions.size()==2&&!step.value("any",false)){
        for(unsigned i=0;i<2;++i){
            const auto& plot=conditions[i];
            const auto& sig=conditions[1-i];
            if(plot[0]=="QUEST_CONTENT_FINISH_PLOT"&&plot[2]==id&&plot[3]==1&&
               sig[0]=="QUEST_CONTENT_LUA_NOTIFY"&&sig[4]==key+"_finish"&&sig[3]==1){
                step["plotSignal"]=Json::array({i,1-i});
                gaps["paired_plot_signals"].push_back(id);
            }
        }
    }
    const auto radius=step.value("guideRange",0u),scene=step.value("guideScene",0u);
    if(!radius||!scene||!step.contains("guidePosition")||!step.contains("lockPoints")||
       conditions.size()!=1||conditions[0][0]!="QUEST_CONTENT_LUA_NOTIFY"||conditions[0][4]!=key)return;
    for(const auto& fail:original.value("failCond",Json::array())){
        if(fail.value("type","")!="QUEST_CONTENT_LEAVE_SCENE_RANGE")continue;
        const auto params=fail.value("param",Json::array());
        if(params.size()<2||params[0]!=scene||params[1]<=radius)continue;
        unsigned origin=0;
        float x,y,z;
        if(std::sscanf(fail.value("param_str","").c_str(),"[%u_%*u:%f,%f,%f",&origin,&x,&y,&z)!=4||origin!=scene)continue;
        auto p=step.at("guidePosition").get<std::array<float,3>>();
        if(std::hypot(x-p[0],y-p[1],z-p[2])>=radius)continue;
        for(const auto& point:step.at("lockPoints"))if(point[0]==scene){
            step["exitCandidate"]={{"center",{x,y,z}},{"outer",params[1]}};
            break;
        }
    }
}
inline void bind_arrival_exits(Json& chains,Json& gaps){
    std::map<unsigned,Json> landings;
    for(const auto& steps:chains)for(const auto& s:steps)if(s.contains("continuation")){
        const auto& dest=s.at("continuation");
        landings[dest.at("parent").get<unsigned>()].push_back(dest);
    }
    for(auto& [parent,steps]:chains.items()){
        const auto it=landings.find(std::stoul(parent));
        for(auto& s:steps)if(s.contains("exitCandidate")){
            auto boundary=s.at("exitCandidate");
            s.erase("exitCandidate");
            if(it==landings.end()||it->second.size()!=1)continue;
            const auto& dest=it->second.front();
            if(dest.at("scene")!=s.at("guideScene") || s.value("rollback",0u)!=dest.at("sub"))continue;
            if(std::ranges::none_of(s.at("lockPoints"),[&](const auto& p){
                return p[0]==dest.at("scene")&&p[1]==dest.at("point");
            }))continue;
            s["exitBoundary"]=boundary;
            gaps["exit_boundaries"].push_back(s.at("sub"));
        }
    }
}
}

#pragma endregion

#pragma region resources/quest_region.hpp
#pragma once
#include "catalog.hpp"
#include <cmath>
#include <set>

namespace astralia::update::catalog {

template<class Walk>
inline Json clock_shooter(const fs::path& excel,const fs::path& bin,const Json& paths,
                         const std::set<std::string>& tags,Walk walk,Json& gaps){
    if(tags.empty())return nullptr;
    std::map<std::string,std::set<unsigned>> platforms;
    std::set<unsigned> bullets;
    for(const auto& row:read_json_optional(excel/"GadgetExcelConfigData.json")){
        if(row.value("type","")=="Bullet")bullets.insert(row.at("id").get<unsigned>());
        if(row.value("type","")=="Platform" && row.contains("jsonName"))
            platforms[row.at("jsonName").get<std::string>()].insert(row.at("id").get<unsigned>());
    }
    auto index=[&](const Json& catalog,const std::string& prefix){
        std::map<std::string,std::set<fs::path>> result;
        for(const auto& table:catalog)if(table.is_object())for(const auto& [key,items]:table.items()){
            if(!key.starts_with(prefix)||key.find("..")!=std::string::npos||!items.is_array())continue;
            for(const auto& name:items)if(name.is_string()&&platforms.contains(name.get<std::string>()))
                result[name.get<std::string>()].insert(bin.parent_path().parent_path()/(key+".json"));
        }
        return result;
    };
    const auto gadgets=index(read_json_optional(bin/"GadgetPath/GadgetPathData.json"),"Data/_BinOutput/Gadget/");
    std::set<fs::path> files;
    for(const auto& [name,options]:index(paths,"Data/_BinOutput/Ability/"))
        if(options.size()==1 && gadgets.contains(name))files.insert(*options.begin());
    Json matches=Json::array();
    for(const auto& file:files){
        ProfileInput input(file);
        if(!input)continue;
        const auto bytes=read_profile_bytes(input,file);
        if(bytes.find("ShieldBarMixin")==std::string::npos||bytes.find("TriggerBullet")==std::string::npos||
            std::ranges::none_of(tags,[&](const auto& tag){return bytes.find(tag)!=std::string::npos;}))continue;
        auto doc=parse_ability_json(bytes);
        for(size_t i=0;i<doc.modifier_keys.size();++i){
            const auto& row=doc.rows.is_array()?doc.rows.at(i):doc.rows.at(doc.source_keys.at(i));
            if(!row.contains("Default"))continue;
            const auto& a=row.at("Default");
            auto name=a.value("abilityName","");
            if(!platforms.contains(name)||platforms.at(name).size()!=1||!gadgets.contains(name)||
                gadgets.at(name).size()!=1||!a.contains("modifiers"))continue;
            const auto id=*platforms.at(name).begin();
            std::set<unsigned> states,shots,accepted;
            std::set<std::string> terminal;
            bool target=false;
            walk(walk,a,[&](const Json& op){
                auto type=op.value("$type","");
                if(type=="ChangeTag"&&op.value("isAdd",false)&&tags.contains(op.value("tag","")))target=true;
                if(type=="AttachToGadgetStateMixin"&&op.value("gadgetState",0u)&&
                    a.at("modifiers").contains(op.value("modifierName","")))states.insert(op.at("gadgetState").get<unsigned>());
                if(type=="TriggerBullet"&&bullets.contains(op.value("bulletID",0u)))shots.insert(op.at("bulletID").get<unsigned>());
                if(type=="ByTargetConfigID")for(const auto& list:op)if(list.is_array())
                    for(const auto& item:list)if(item.is_number_unsigned()&&bullets.contains(item.get<unsigned>()))accepted.insert(item.get<unsigned>());
                if(type=="ShieldBarMixin"&&op.contains("onShieldBroken"))
                    walk(walk,op.at("onShieldBroken"),[&](const Json& action){
                        if(action.value("$type","")=="ApplyModifier")terminal.insert(action.value("modifierName",""));
                    });
            });
            if(!target||states.size()!=1||shots.empty()||!std::ranges::includes(accepted,shots)||terminal.size()!=1)continue;
            const auto& order=doc.modifier_keys.at(i);
            auto death=std::find(order.begin(),order.end(),*terminal.begin());
            if(death==order.end())continue;
            bool kills=false;
            for(const auto& op:a.at("modifiers").at(*death).value("onAdded",Json::array()))
                if(op.value("$type","")=="KillSelf")for(const auto& field:op)
                    if(field.is_array()&&field.size()==1&&field[0]==id)kills=true;
            if(!kills)continue;
            auto cfg=read_json_optional(*gadgets.at(name).begin());
            if(!cfg.contains(name))continue;
            const auto& model=cfg.at(name);
            auto abilities=model.value("abilities",Json::array());
            if(abilities.size()!=1||abilities.front().value("abilityName","")!=name)continue;
            auto globals=model.value("globalValue",Json::object()).value("initServerGlobalValues",Json::object());
            if(globals.empty()||!std::ranges::all_of(globals,[](const Json& v){return v.is_number();}))continue;
            matches.push_back({{"model",id},{"ability",name},{"state",*states.begin()},{"bullets",shots},
                {"globals",globals},{"deathModifier",std::distance(order.begin(),death)}});
        }
    }
    if(matches.size()==1)return matches.front();
    gaps["unresolved_regional_shooters"].push_back({{"tags",tags},{"matches",matches.size()}});
    return nullptr;
}

inline void compile_region_skills(Json& chains,const fs::path& excel,const fs::path& bin,Json& gaps){
    using Names=std::set<std::string>;
    std::map<unsigned,Names> common;
    for(const auto& row:read_json_optional(excel/"WorldAreaConfigData.json")){
        auto scene=row.value("sceneID",0u);
        if(!scene||row.value("areaType","")!="LEVEL_1")continue;
        Names groups;
        for(auto field:{"teamAbilityGroupList","avatarAbilityList"})
            for(const auto& s:row.value(field,Json::array()))if(s.is_string())groups.insert(s.get<std::string>());
        if(common.contains(scene))std::erase_if(common[scene],[&](const auto& s){return !groups.contains(s);});
        else common[scene]=std::move(groups);
    }
    std::map<unsigned,std::string> skills;
    for(const auto& s:read_json_optional(excel/"AvatarSkillExcelConfigData.json"))
        if(s.contains("abilityName"))skills[s.at("id").get<unsigned>()]=s.at("abilityName");
    std::map<std::string,std::set<unsigned>> buttons;
    for(const auto& s:read_json_optional(excel/"ActivitySkillExcelConfigData.json"))
        if(s.value("skillTarget","")=="AST_TEAM"&&s.contains("abilityName"))
            buttons[s.at("abilityName").get<std::string>()].insert(s.at("id").get<unsigned>());
    const auto paths=read_json_optional(bin/"AbilityPath/AbilityPathData.json");
    auto walk=[](auto&& self,const Json& root,auto&& visit)->void{
        if(root.is_object())visit(root);
        if(root.is_structured())for(const auto& v:root)self(self,v,visit);
    };
    for(const auto& [scene,groups]:common)for(const auto& [team,ids]:buttons){
        if(team.empty()||std::ranges::none_of(groups,[&](const auto& s){return s==team||s.starts_with(team+"_");}))continue;
        auto reject=[&](){
            gaps["unresolved_region_skills"].push_back({{"scene",scene},{"team",team}});
        };
        Names files;
        for(const auto& table:paths)if(table.is_object())for(const auto& [key,items]:table.items()){
            if(key.starts_with("Data/_BinOutput/Ability/") && key.find("..")==std::string::npos &&
               items.is_array() && std::find(items.begin(),items.end(),team)!=items.end())files.insert(key);
        }
        if(files.size()!=1){reject();continue;}
        auto data=read_json_optional(bin.parent_path().parent_path()/(*files.begin()+".json"));
        std::map<std::string,const Json*> dynamic;
        walk(walk,data,[&](const Json& v){
            if(v.value("isDynamicAbility",false)&&v.contains("abilityName"))
                dynamic[v.at("abilityName").get<std::string>()]=&v;
        });
        if(!dynamic.contains(team)){reject();continue;}
        const auto& controller=*dynamic.at(team);
        std::set<unsigned> gates;
        Names writes;
        walk(walk,controller,[&](const Json& v){
            auto type=v.value("$type","");
            if(type=="SetGlobalValueV2" && v.value("target","")=="Team" && v.contains("key"))
                writes.insert(v.at("key").get<std::string>());
            if(type!="AttachModifierToPredicateMixin"||!v.contains("modifierName")||!controller.contains("modifiers"))return;
            const auto name=v.at("modifierName").get<std::string>();
            if(!controller.at("modifiers").contains(name))return;
            bool registered=false;
            walk(walk,controller.at("modifiers").at(name),[&](const Json& m){
                if(m.value("$type","")=="ActivitySkillMixin")
                    for(const auto& value:m)if(value.is_number_unsigned()&&ids.contains(value.get<unsigned>()))registered=true;
            });
            if(!registered)return;
            for(const auto& pred:v.value("predicates",Json::array()))if(pred.value("target","")=="Target")
                for(const auto& value:pred)if(value.is_array()&&value.size()==1&&value[0].is_number_unsigned())
                    gates.insert(value[0].get<unsigned>());
        });
        if(gates.size()!=1){reject();continue;}
        const auto gate=*gates.begin();
        std::map<std::string,Names> handlers;
        for(const auto& [name,body]:dynamic){
            auto suffix=name.find("_AvatarAbility");
            if(suffix==std::string::npos)continue;
            bool linked=false,missing=false;
            Names targets;
            walk(walk,*body,[&](const Json& v){
                const auto type=v.value("$type","");
                if(type=="AttachModifierToGlobalValueMixin"&&v.value("globalValueTarget","")=="Team"&&
                   writes.contains(v.value("globalValueKey","")))linked=true;
                if(type!="SwitchSkillIDMixin")return;
                auto id=v.value("skillID",0u);
                if(!skills.contains(id)||!dynamic.contains(skills.at(id)))missing=true;
                else targets.insert(skills.at(id));
            });
            if(!linked||missing||targets.empty())continue;
            for(const auto& group:groups){
                auto at=group.find("_AvatarAbility");
                if(at!=std::string::npos && name.starts_with(group.substr(0,at)))handlers[name]=targets;
            }
        }
        if(handlers.size()!=1){reject();continue;}
        const auto& [handler,targets]=*handlers.begin();

        Names registered;
        bool unresolved_registration=false;
        walk(walk,controller,[&](const Json& v){
            if(v.value("$type","")!="CurLocalAvatarMixinV2"||!controller.contains("modifiers"))return;
            const auto key=v.value("modifierName","");
            if(!controller.at("modifiers").contains(key))return;
            for(const auto& op:controller.at("modifiers").at(key).value("onAdded",Json::array())){
                if(op.value("$type","")!="AddAvatarSkillInfo")continue;
                const auto id=op.value("skillID",0u);
                if(skills.contains(id))registered.insert(skills.at(id));
                else unresolved_registration=true;
            }
        });
        if(unresolved_registration){reject();continue;}
        if(!registered.empty()&&!std::ranges::includes(registered,targets)){
            reject();continue;
        }
        Json avatars=Json::array();
        for(const auto& skill:targets)avatars.push_back(skill);
        avatars.push_back(handler);
        if(!registered.empty())gaps["regional_skill_bindings"].push_back({
            {"scene",scene},{"team",team},{"registered",registered},{"handler",handler},{"targets",targets}});
        Names tags;
        for(const auto& skill:targets)walk(walk,*dynamic.at(skill),[&](const Json& v){
            if(v.value("$type","")=="ByHasTag" && v.value("target","")=="Target" && v.contains("tag"))
                tags.insert(v.at("tag").get<std::string>());
        });
        auto shooter=clock_shooter(excel,bin,paths,tags,walk,gaps);
        std::set<unsigned> helpers;
        walk(walk,controller,[&](const Json& v){
            if(v.value("$type","")=="PlayerChildGadgetHelperMixin" && v.value("gadgetID",0u))
                helpers.insert(v.at("gadgetID").get<unsigned>());
        });

        std::map<std::string,std::set<unsigned>> affixes;
        for(const auto& row:read_json_optional(excel/"MonsterAffixExcelConfigData.json"))
            if(row.value("preAdd",false))for(const auto& name:row.value("abilityName",Json::array()))
                if(name.is_string())affixes[name.get<std::string>()].insert(row.at("id").get<unsigned>());
        Json options=Json::array();
        Names candidates;
        if(!tags.empty())for(const auto& table:paths)if(table.is_object())for(const auto& [key,items]:table.items()){
            if(!key.starts_with("Data/_BinOutput/Ability/") || key.find("..")!=std::string::npos ||
                key.find("/MonsterAffixAbilities/")==std::string::npos || !items.is_array())continue;
            if(std::ranges::any_of(items,[&](const Json& v){return v.is_string() && affixes.contains(v.get<std::string>());}))
                candidates.insert(key);
        }
        for(const auto& path:candidates){
            auto file=read_json_optional(bin.parent_path().parent_path()/(path+".json"));
            walk(walk,file,[&](const Json& body){
                if(!body.contains("modifiers")||!body.contains("abilityName")||!body.at("abilityName").is_string())return;
                auto name=body.at("abilityName").get<std::string>();
                if(!affixes.contains(name))return;
                Names adds;
                walk(walk,body,[&](const Json& m){
                    if(m.value("$type","")=="ChangeTag"&&m.value("isAdd",false)&&m.contains("tag"))
                        adds.insert(m.at("tag").get<std::string>());
                });
                if(!std::ranges::includes(adds,tags))return;
                const auto& mods=body.at("modifiers");
                walk(walk,body,[&](const Json& m){
                    if(m.value("$type","")!="AttachModifierToSelfGlobalValueNoInitMixin" || !m.contains("globalValueKey"))return;
                    auto slots=m.value("modifierNameSteps",Json::array()),bounds=m.value("valueSteps",Json::array());
                    if(slots.size()!=2||bounds.size()!=3)return;
                    for(unsigned i=0;i<2;i++){
                        auto active=slots[i].get<std::string>(),off=slots[1-i].get<std::string>();
                        if(!mods.contains(active)||!mods.contains(off))continue;
                        bool hidden=false,managed=false;
                        for(const auto& a:mods.at(off).value("onAdded",Json::array()))
                            if(a.value("$type","")=="EnableAIStealthy"&&a.value("enable",false))hidden=true;
                        for(const auto& a:mods.at(active).value("onAdded",Json::array()))
                            if(a.value("$type","")=="AttachModifier"&&mods.contains(a.value("modifierName","")))managed=true;
                        if(!hidden||!managed||!bounds[i].is_number()||!bounds[i+1].is_number()||bounds[i]>=bounds[i+1])continue;
                        for(auto id:affixes.at(name))options.push_back(Json::array({id,m.at("globalValueKey"),
                            (bounds[i].get<double>()+bounds[i+1].get<double>())/2.}));
                    }
                });
            });
        }
        std::string region;
        for(const auto& row:read_json_optional(excel/"SceneExcelConfigData.json"))if(row.value("id",0u)==scene){
            auto script=row.value("scriptData",""),level=row.value("levelEntityConfig","");
            const auto sep=script.find('_');
            if(sep!=std::string::npos && sep>0 && level.ends_with("_"+script.substr(0,sep)))region=script.substr(0,sep);
        }
        std::map<std::string,unsigned> models;
        if(!region.empty())for(const auto& row:read_json_optional(excel/"MonsterExcelConfigData.json")){
            auto name=row.value("monsterName","");
            if(row.value("type","")=="MONSTER_ORDINARY" && !row.value("ai","").empty() &&
                name.find("_"+region+"_")!=std::string::npos)models.emplace(name,row.at("id").get<unsigned>());
        }
        std::set<unsigned> successors;
        for(const auto& steps:chains)for(const auto& step:steps)
            if(step.at("sub")==gate && step.value("guideScene",0u)==scene)successors.insert(steps.front().at("sub").get<unsigned>());
        for(bool more=true;more;){
            more=false;
            for(const auto& steps:chains)if(!steps.empty()&&successors.contains(steps.front().at("sub")))
                for(const auto& s:steps)if(s.contains("nextChapter"))more|=successors.insert(s.at("nextChapter").get<unsigned>()).second;
        }
        size_t count=0;
        for(auto& steps:chains){
            if(steps.empty()||!successors.contains(steps.front().at("sub")))continue;
            bool active=std::ranges::none_of(steps,[&](const Json& s){return s.at("sub")==gate;});
            bool tutorial=false;
            Json stand;
            for(auto& step:steps){
                if(step.at("sub")==gate){
                    active=step.value("guideScene",0u)==scene && step.value("content",0u)!=0;
                    tutorial=active;
                    if(step.contains("talkAnchor") && step.at("talkAnchor").at("scene")==scene)
                        stand=step.at("talkAnchor").value("stand",Json::array());
                    continue;
                }
                const bool first=std::exchange(tutorial,false);
                if(!active||step.value("guideScene",scene)!=scene)continue;
                step["regionalAbilities"]=Json::array({scene,gate,Json::array({team}),avatars});
                if(!helpers.empty())step["regionalHelpers"]=helpers;

                if(first && !shooter.is_null() && step.value("inferredGuard",false) &&
                    step.contains("missingCombatGroup") && !step.contains("devices") && !step.contains("gadgets")){
                    const auto& p=step.at("guidePosition");
                    auto r=step.value("guideRotation",Json::array({0,0,0}));
                    auto device=shooter;
                    if(stand.size()==3 && stand!=p){
                        device["approach"]=stand;
                        if(!step.contains("guideRotation"))
                            r[1]=std::atan2(stand[0].get<double>()-p[0].get<double>(),
                                stand[2].get<double>()-p[2].get<double>())*180/std::acos(-1.);
                    }
                    step["devices"]=Json::array({Json::array({shooter.at("model"),scene,p[0],p[1],p[2],r[0],r[1],r[2]})});
                    step["combatDevice"]=device;
                    step.erase("inferredGuard");step.erase("enemies");step.erase("enemyLevels");
                    auto& gs=gaps["inferred_guards"];
                    gs.erase(std::remove_if(gs.begin(),gs.end(),[&](const Json& v){return v.at("sub")==step.at("sub");}),gs.end());
                    auto& ls=gaps["missing_enemy_levels"];
                    ls.erase(std::remove(ls.begin(),ls.end(),step.at("sub")),ls.end());
                    gaps["inferred_combat_devices"].push_back({{"sub",step.at("sub")},{"group",step.at("missingCombatGroup")},
                        {"model",shooter.at("model")},{"rotationProvided",step.contains("guideRotation")},
                        {"approachFromDialogue",device.contains("approach")}});
                }
                if(step.value("inferredGuard",false)){
                    if(options.size()!=1){reject();}
                    else{
                        step["targetAffix"]=options.front();
                        if(!models.empty()){

                            auto [name,id]=*models.begin();
                            step["enemies"][0][0]=id;
                            for(auto& diag:gaps["inferred_guards"])if(diag.at("sub")==step.at("sub")){
                                diag["monster"]=id;diag["source"]="regional ordinary substitute";diag["model"]=name;
                            }
                        }else reject();
                        gaps["region_targets"].push_back({{"sub",step.at("sub")},{"tags",tags},{"affix",options.front()}});
                    }
                }
                ++count;
            }
        }
        if(count)gaps["region_skills"].push_back({{"scene",scene},{"team",team},{"gate",gate},{"avatars",avatars},{"steps",count}});
        else reject();
    }
}
}

#pragma endregion

#pragma region resources/quest_routes.hpp
#pragma once
#include "catalog.hpp"
#include <cmath>

namespace astralia::update::catalog {
inline void world_routes(Json& chains,const Json& mains,const fs::path& excel,Json& gaps){
    std::map<unsigned,unsigned> chapter;
    std::map<unsigned,std::string> family;
    for(const auto& c:read_json_optional(excel/"ChapterExcelConfigData.json")){
        if(c.value("questType","")!="WQ")continue;
        unsigned id=c.at("id");
        family[id]=c.value("chapterIcon","");
    }
    for(const auto& m:mains)if(m.value("type","")=="WQ" && chains.contains(m.at("id").dump()))
        chapter[m.at("id")]=m.value("chapterId",0u);
    std::map<unsigned,std::set<unsigned>> before,after;
    for(const auto& rel:read_json_optional(excel/"MainQuestFmtQuestRelateExcelConfigData.json")){
        auto to=rel.value("mainQuestID",0u);
        if(!chapter.contains(to)||!chapter.at(to))continue;
        for(const auto& ids:rel)if(ids.is_array())for(const auto& x:ids){
            if(!x.is_number_unsigned())continue;
            auto from=x.get<unsigned>();
            if(from==to||!chapter.contains(from)||!chapter.at(from))continue;
            auto a=chapter.at(from),b=chapter.at(to);
            if(a!=b && (family[a].empty()||family[a]!=family[b]))continue;
            before[to].insert(from);after[from].insert(to);
        }
    }
    for(const auto& [parent,c]:chapter){
        auto& steps=chains.at(std::to_string(parent));
        if(steps.empty())continue;
        if(after[parent].size()==1){
            auto to=*after[parent].begin();
            const auto& dest=chains.at(std::to_string(to));
            auto end=std::find_if(steps.begin(),steps.end(),[](const Json& v){return v.value("finishParent",false);});
            if(end!=steps.end() && !dest.empty() && before[to].size()==1 && !end->contains("continuation")
                && !end->contains("worldUnlocks") && !after[to].contains(parent)
                && std::count_if(steps.begin(),steps.end(),[](const Json& v){return v.value("finishParent",false);})==1){
                (*end)["nextChapter"]=dest.front().at("sub");
                gaps["walking_continuations"].push_back({end->at("sub"),end->at("nextChapter")});
            }
        }else if(after[parent].size()>1)gaps["ambiguous_continuations"].push_back(parent);
    }
}

inline void quest_routes(Json& chains, const Json& mains, const Json& marks,
                         const fs::path& excel,const fs::path& bin,Json& gaps) {
    std::map<unsigned,unsigned> chapters;
    for(const auto& m:mains)if(auto c=m.value("chapterId",0u))chapters[m.value("id",0u)]=c;
    std::map<unsigned,std::set<unsigned>> next,prev;
    for(const auto& rel:read_json_optional(excel/"MainQuestFmtQuestRelateExcelConfigData.json")){
        const auto id=rel.value("mainQuestID",0u);
        if(!chapters.contains(id))continue;
        for(const auto& field:rel) {
            if(!field.is_array()||field.empty()||!std::ranges::all_of(field,[&](const Json& v){
                if(!v.is_number_unsigned())return false;
                auto p=v.get<unsigned>();
                return p!=id && chapters.contains(p) && chapters.at(p)==chapters.at(id);
            }))continue;
            for(unsigned p:field){next[p].insert(id);prev[id].insert(p);}
        }
    }
    gaps["chapter_transitions"]=Json::array();
    for(auto& [key,steps]:chains.items())for(auto& finish:steps){
        if(!finish.value("finishParent",false)||!finish.contains("worldUnlocks"))continue;
        const auto parent=static_cast<unsigned>(std::stoul(key));
        const auto sub=finish.at("sub").get<unsigned>();
        auto reject=[&](){gaps["unresolved_transitions"].push_back({{"sub",sub}});};
        if(next[parent].size()!=1){reject();continue;}
        auto to=*next.at(parent).begin();
        auto k=std::to_string(to);
        if(prev[to].size()!=1||next[to].contains(parent)||!chains.contains(k)||chains.at(k).empty()){
            reject();continue;
        }
        auto& dest=chains.at(k);
        const auto& first=dest.front();
        const auto scene=first.value("guideScene",0u);
        const auto& unlock=finish.at("worldUnlocks");
        if(!scene||std::find(unlock.begin(),unlock.end(),scene)==unlock.end()||!first.contains("guidePosition")){
            reject();continue;
        }
        const auto points=read_json_optional(bin/"Scene/Point"/("scene"+std::to_string(scene)+"_point.json"));
        std::map<unsigned,Json> choices;
        for(const auto& mark:marks){
            if(mark.at("parent")!=to||mark.at("scene")!=scene)continue;
            for(const auto& step:dest){
                if(step.at("sub")!=mark.at("sub")||!step.contains("lockPoints")||
                   step.value("guideScene",0u)!=scene||!step.contains("guidePosition")||
                   !step.value("guideRange",0u))continue;
                for(const auto& pair:step.at("lockPoints")){
                    if(pair[0]!=scene||!points.contains("points"))continue;
                    auto id=pair[1].get<unsigned>();
                    auto name=std::to_string(id);
                    if(!id||!points.at("points").contains(name))continue;
                    const auto& pt=points.at("points").at(name);
                    if(!pt.contains("tranPos")||!pt.contains("tranRot"))continue;
                    auto xyz=[](const Json& v){return Json::array({axis_value(v,"x"),axis_value(v,"y"),axis_value(v,"z")});};
                    auto pos=xyz(pt.at("tranPos"));
                    auto inside=[&](const Json& target){
                        double d=0;
                        for(int i=0;i<3;++i)d+=std::pow(pos[i].get<double>()-target[i].get<double>(),2);
                        return d<=std::pow(step.at("guideRange").get<double>(),2);
                    };
                    if(inside(mark.at("position"))&&inside(first.at("guidePosition"))&&inside(step.at("guidePosition")))
                        choices[id]={{"parent",to},{"sub",first.at("sub")},{"scene",scene},{"point",id},
                            {"position",pos},{"rotation",xyz(pt.at("tranRot"))}};
                }
            }
        }
        if(choices.size()!=1){reject();continue;}
        finish["continuation"]=choices.begin()->second;
        gaps["chapter_transitions"].push_back({{"from",sub},{"to",finish.at("continuation")}});
    }
}

inline void compile_quest_placements(Json& chains,const std::set<unsigned>& ordinary,Json& gaps) {
    using Votes=std::map<unsigned,std::map<unsigned,unsigned>>;
    Votes widths,enemies;
    std::map<unsigned,unsigned> all_enemies;
    for(const auto& steps:chains)for(const auto& s:steps){
        for(auto name:{"notify","suites"})if(s.contains(name))for(const auto& op:s.at(name))
            if(op[1]>0)++widths[op[0].get<unsigned>()][op[1].dump().size()];
        if(s.contains("enemies"))for(const auto& e:s.at("enemies"))
            if(ordinary.contains(e[0].get<unsigned>())){
                ++enemies[e[1].get<unsigned>()][e[0].get<unsigned>()];
                ++all_enemies[e[0].get<unsigned>()];
            }
    }
    auto unique=[](const auto& votes){
        unsigned winner=0,count=0;
        for(auto [value,n]:votes) {
            if(n>count){winner=value;count=n;}
            else if(n==count)winner=0;
        }
        return winner;
    };
    for(auto& steps:chains)for(auto& s:steps){
        const auto scene=s.value("guideScene",0u);
        if(s.contains("guideReference")&&s.at("guideReference").dump().size()==unique(widths[scene]))
            s["groups"].push_back(s.at("guideReference"));
        if(s.erase("needsGuard")){

            const bool global=enemies[scene].empty()&&(s.contains("missingCombatGroup")||s.contains("missingCombatGroups"));
            const auto id=global?unique(all_enemies):unique(enemies[scene]);
            if(!id){gaps["unresolved_guards"].push_back(s.at("sub"));continue;}
            const auto& p=s.at("guidePosition");
            const auto r=s.value("guideRotation",Json::array({0,0,0}));
            s["enemies"]=Json::array({Json::array({id,scene,p[0],p[1],p[2],r[0],r[1],r[2]})});
            s["enemyLevels"]=Json::array({0});
            s["inferredGuard"]=true;
            gaps["inferred_guards"].push_back({{"sub",s.at("sub")},{"monster",id},
                {"missingGroup",s.value("missingCombatGroup",0u)},{"missingGroups",s.value("missingCombatGroups",Json::array())},
                {"rotationProvided",s.contains("guideRotation")},
                {"source",global?"global quest placement frequency":"scene placement frequency"}});
        }
        if(s.contains("enemyLevels")&&std::ranges::any_of(s.at("enemyLevels"),[](const Json& v){return v==0;}))
            gaps["missing_enemy_levels"].push_back(s.at("sub"));
    }
}
}

#pragma endregion

#pragma region resources/quest_state.hpp
#pragma once
#include "catalog.hpp"
#include "pattern.hpp"
#include <charconv>
#include <set>

namespace astralia::update::catalog {

struct StateBindings {
    using Key=std::pair<unsigned,unsigned>;
    struct Placement {unsigned scene,model,initial; Json row;};
    struct Option {unsigned source,choice,target,value;};
    std::map<std::string,unsigned> names;
    std::map<Key,Placement> slots;
    std::set<Key> ambiguous;
    std::map<unsigned,std::vector<Option>> actions;
    std::set<unsigned> interactive;
    std::optional<unsigned> state(std::string name)const{
        if(name.starts_with("GadgetState."))name.erase(0,12);
        if(names.contains(name))return names.at(name);
        unsigned v{};
        auto [end,ec]=std::from_chars(name.data(),name.data()+name.size(),v);
        if(ec==std::errc{}&&end==name.data()+name.size())return v;
        return {};
    }
    void add(unsigned group,unsigned cfg,unsigned scene,unsigned model,const Json& row,std::string tail){
        static const auto initial=compile_pattern(R"(\bstate\s*=\s*([a-zA-Z0-9_.]+))");
        std::smatch m;
        auto v=state(std::regex_search(tail,m,initial)?m.str(1):"Default");
        Key k{group,cfg};
        if(!v||!slots.emplace(k,Placement{scene,model,*v,row}).second)ambiguous.insert(k);
    }
    void options(unsigned group,const std::string& text){
        if(text.find("EVENT_SELECT_OPTION_")==std::string::npos)return;
        static const auto condition=compile_pattern(R"(function\s+condition_EVENT_SELECT_OPTION_(\d+)\([^)]*\)([\s\S]*?)\nend\b)");
        static const auto src=compile_pattern(R"((\d+)\s*~=\s*evt\.param1\b)");
        static const auto choice=compile_pattern(R"((\d+)\s*~=\s*evt\.param2\b)");
        static const auto write=compile_pattern(R"(ScriptLib\.SetGadgetStateByConfigId\(context,\s*(\d+),\s*([\w.]+)\))");
        static const auto enable=compile_pattern(R"(ScriptLib\.SetWorktopOptionsByGroupId\(context,\s*(\d+),\s*(\d+),\s*\{\s*(\d+)\s*\})");
        std::set<Key> known;
        for(std::sregex_iterator it(text.begin(),text.end(),enable),end;it!=end;++it)
            if(std::stoul(it->str(1))==group)known.emplace(std::stoul(it->str(2)),std::stoul(it->str(3)));
        for(std::sregex_iterator it(text.begin(),text.end(),condition),end;it!=end;++it){
            auto body=it->str(2);
            std::smatch a,b;
            if(!std::regex_search(body,a,src)||!std::regex_search(body,b,choice)||
               body.find("ScriptLib.")!=std::string::npos||body.find("evt.param3")!=std::string::npos)continue;
            unsigned cfg=std::stoul(a[1]),option=std::stoul(b[1]);
            if(!known.contains({cfg,option}))continue;
            auto begin=text.find("function action_EVENT_SELECT_OPTION_"+it->str(1)+"(");
            if(begin==std::string::npos)continue;
            auto last=text.find("\nend",begin);
            if(last==std::string::npos)continue;
            auto action=text.substr(begin,last-begin);
            if(action.find("GetGroupVariable")!=std::string::npos||action.find("GetGadgetState")!=std::string::npos)continue;
            for(std::sregex_iterator w(action.begin(),action.end(),write);w!=end;++w)
                if(auto v=state(w->str(2)))actions[group].push_back({cfg,option,unsigned(std::stoul(w->str(1))),*v});
        }
    }
    void apply(Json& step,Json& gaps,const std::set<unsigned>& valid)const{
        auto secondary=step.value("secondary",Json::array());
        auto bind=[&](unsigned group,unsigned cfg)->Json*{
            Key k{group,cfg};
            if(ambiguous.contains(k)||!slots.contains(k))return nullptr;
            const auto& d=slots.at(k);
            if(!valid.contains(d.model)||step.value("guideScene",d.scene)!=d.scene)return nullptr;
            if(step.contains("gadgets"))for(const auto& g:step.at("gadgets"))if(g[1]==d.model)return nullptr;
            if(step.contains("stateDevices"))for(auto& v:step.at("stateDevices"))
                if(v.at("group")==group&&v.at("config")==cfg)return &v;
            auto& list=step["devices"];
            if(list.is_null())list=Json::array();
            auto it=std::find(list.begin(),list.end(),d.row);
            const auto index=it-list.begin();
            if(it==list.end())list.push_back(d.row);
            step["guideScene"]=d.scene;
            step["stateDevices"].push_back({{"index",index},{"group",group},{"config",cfg},
                {"initial",d.initial},{"interactive",interactive.contains(d.model)}});
            return &step["stateDevices"].back();
        };
        for(unsigned i=0;i<step.at("conditions").size();++i){
            const auto& c=step.at("conditions")[i];
            if(c[0]!="QUEST_CONTENT_GADGET_STATE_CHANGE")continue;
            unsigned group=c[2],cfg=i<secondary.size()?secondary[i].get<unsigned>():0;
            const auto value=state(c[4].get<std::string>());
            Json info={{"sub",step.at("sub")},{"group",group},{"config",cfg},{"state",c[4]}};
            if(!group||!cfg||!value||!bind(group,cfg)){

                gaps["unresolved_state_devices"].push_back(info);
                continue;
            }
            if(actions.contains(group))for(const auto& a:actions.at(group)){
                if(a.target!=cfg||a.value!=*value)continue;
                if(auto* source=bind(group,a.source)){
                    (*source)["options"].push_back(Json::array({a.choice,cfg,*value}));
                    gaps["worktop_actions"].push_back(info);
                }
            }
            gaps["resolved_state_devices"].push_back(info);
        }
    }
};
}

#pragma endregion

#pragma region resources/region_journal.hpp
#pragma once
#include "catalog.hpp"
#include <set>

namespace astralia::update::catalog {

inline Json region_journals(const fs::path& excel,Json& issues){
    const auto bin=excel.parent_path()/"_BinOutput";
    const auto paths=read_json_optional(bin/"AbilityPath/AbilityPathData.json");
    const auto areas=read_json_optional(excel/"WorldAreaConfigData.json");
    Json result=Json::array();
    for(const auto& cfg:read_json_optional(excel/"MareBookOverallExcelConfigData.json")){
        const auto scene=cfg.value("sceneId",0u);
        if(!scene)continue;
        std::map<std::string,std::set<unsigned>> groups;
        for(const auto& a:areas){
            if(a.value("sceneID",0u)!=scene||a.value("areaType","")!="LEVEL_1")continue;
            for(const auto& g:a.value("teamAbilityGroupList",Json::array())){
                auto alias=g.get<std::string>();
                if(!alias.starts_with("DynamicAbility_")||!alias.ends_with("Book_TeamAbility"))continue;
                auto name=alias.substr(std::string("DynamicAbility_").size());
                name.resize(name.size()-std::string("Ability").size());
                for(auto field:{"id","areaID1"})if(auto id=a.value(field,0u))groups[name].insert(id);
            }
        }
        for(const auto& [name,ids]:groups){
            std::set<std::string> files;
            for(const auto& table:paths)if(table.is_object())for(const auto& [file,list]:table.items())
                if(file.starts_with("Data/_BinOutput/Ability/")&&file.find("..")==std::string::npos&&
                    list.is_array()&&std::find(list.begin(),list.end(),name)!=list.end())files.insert(file);
            std::set<std::tuple<std::string,float,float>> values;
            if(files.size()==1)for(const auto& row:read_json_optional(bin.parent_path().parent_path()/(*files.begin()+".json"))){
                if(!row.contains("Default"))continue;
                const auto& a=row.at("Default");
                if(a.value("abilityName","")!=name||!a.value("isDynamicAbility",false))continue;
                for(const auto& m:a.value("modifiers",Json::object())){
                    auto valid=[](const Json& op){
                        return op.value("$type","")=="SetGlobalValueV2"&&op.value("target","")=="Team"&&
                            op.value("key","").ends_with("BookAvailable");
                    };
                    for(const auto& on:m.value("onAdded",Json::array()))if(valid(on))
                        for(const auto& off:m.value("onRemoved",Json::array()))if(valid(off)&&off.at("key")==on.at("key"))
                            values.emplace(on.at("key").get<std::string>(),on.value("value",0.f),off.value("value",0.f));
                }
            }
            if(values.size()!=1||ids.empty()){
                issues.push_back({{"ability",name},{"scene",scene}});
                continue;
            }
            const auto& [key,on,off]=*values.begin();
            Json bounds=Json::array();
            auto map=read_json_optional(bin/"Scene/WorldArea"/("scene"+std::to_string(scene)+"_worldArea.json"));
            if(map.contains("level1Areas"))for(const auto& wrapper:map.at("level1Areas")){
                if(!wrapper.contains("level1Area"))continue;
                const auto& area=wrapper.at("level1Area");
                const auto id=area.value("id1",0u);
                if(!id||!area.contains("polygonData"))continue;
                const auto& p=area.at("polygonData");
                if(!p.contains("minArea")||!p.contains("maxArea"))continue;
                const auto& low=p.at("minArea");
                const auto& high=p.at("maxArea");
                const auto x=coordinate(low,"x"),z=coordinate(low,"z"),u=coordinate(high,"x"),v=coordinate(high,"z");
                if(!x||!z||!u||!v)continue;
                bounds.push_back(Json::array({id,*x,*z,*u,*v}));
            }
            result.push_back({{"scene",scene},{"areas",ids},{"bounds",bounds},{"ability",name},{"key",key},{"active",on},{"inactive",off}});
        }
        if(groups.empty())issues.push_back({{"scene",scene}});
    }
    return result;
}
}

#pragma endregion

#pragma region resources/wish_art.hpp
#pragma once
#include <nlohmann/json.hpp>
#include <string_view>
#include <stdexcept>
#include <string>

namespace astralia::update::catalog {
struct WishArt {
    std::string panel, prefab, preview, background;
};

inline WishArt mixed_wish_art(const nlohmann::json& spec, const nlohmann::json& family) {
    const auto bg=spec.value("background_sprite","");
    const auto base=family.value("prefab","");
    const auto panel=family.value("panel","");
    const auto preview=family.value("preview","");
    const auto split=bg.find('_');
    constexpr std::string_view role="_Bg";
    if (!family.value("gacha_flag",false) || panel.empty() || base.size()<=panel.size()
        || !base.ends_with(panel) || !preview.ends_with(base)
        || split==std::string::npos || split==0 || !preview.starts_with(bg.substr(0,split+1))
        || !bg.ends_with(role) || bg.size()<=split+1+role.size()
        || bg.find_first_not_of("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_")!=std::string::npos)
        throw std::runtime_error("");
    const auto prefab=bg.substr(split+1,bg.size()-split-1-role.size());
    if (!prefab.starts_with(base) || prefab==base)
        throw std::runtime_error("");
    const auto variant=prefab.substr(base.size());
    return {panel+variant,prefab,preview+variant,bg};
}
}

#pragma endregion

#pragma region resources/wish_frames.hpp
#pragma once
#include "catalog.hpp"
#include <map>
#include <set>
#include <regex>

namespace astralia::update::catalog {

inline auto wish_avatar_styles(const fs::path& excel, const auto& record) {
    std::map<unsigned,std::string> elements;
    for(const auto& row : read_json_optional(excel/"AvatarSkillExcelConfigData.json")) {
        auto element = row.value("costElemType","");
        if(!element.empty() && element!="None") elements[row.value("id",0u)] = element;
    }
    std::map<unsigned,unsigned> energy;
    for(const auto& row : read_json_optional(excel/"AvatarSkillDepotExcelConfigData.json"))
        if(row.value("energySkill",0u)) energy[row.value("id",0u)]=row.at("energySkill").get<unsigned>();
    std::map<std::string,Json> avatars;
    for(const auto& row : read_json_optional(excel/"AvatarExcelConfigData.json")) {
        const auto depot = energy.find(row.value("skillDepotId",0u));
        const auto skill = depot == energy.end() ? elements.end() : elements.find(depot->second);
        const auto card = row.value("gachaCardNameHash",0ULL);
        if (skill!=elements.end() && card && row.contains("nameTextMapHash"))
            record(row.at("nameTextMapHash").dump(),skill->second);
        avatars[std::to_string(row.value("id",0u))] = {
            {"element",skill==elements.end() ? "" : skill->second},
            {"tab",card ? std::to_string(card) : ""}};
    }
    return avatars;
}

struct WishFrames {
    std::string prefix, candidates, diagnostic;
};

inline WishFrames wish_frames(const Json& literals, const Json& manual,
                              const std::map<std::string,std::set<std::string>>& elements,
                              const auto& lookup) {

    const std::regex path(R"(^(([\w/]+/)GachaShowPanel_)([A-Za-z]+)([0-9]+)$)");
    std::set<std::string> formats;
    std::map<std::tuple<std::string,std::string,size_t>,std::string> families;
    for (const auto& row:literals) {
        auto s=row.value("value","");
        if (s.ends_with("/{0}")) formats.insert(s.substr(0,s.size()-3));
        if (s.find("/GachaShowPanel_")==std::string::npos) continue;
        std::smatch m;
        if (std::regex_match(s,m,path))
            families[{m[1].str(),m[3].str(),m[4].length()}]=m[2];
    }
    std::erase_if(families,[&](const auto& it){return !formats.contains(it.second);});
    if (families.size()!=1) return {{},{},"expected one wish prefab family, found "+std::to_string(families.size())};
    const auto& [prefix,series,width]=families.begin()->first;
    struct Entry {
        std::string title;
        std::set<std::string> names;
    };
    std::map<std::string,Entry> panels;
    const std::string start="UI_GACHA_SHOW_PANEL_"+series;
    const std::regex key(R"(([0-9]+)_(TITLE|UP1_NAME[0-9]*))");
    for (const auto& row:manual) {
        auto id=row.value("textMapId","");
        if (!id.starts_with(start) || !row.contains("textMapContentTextMapHash")) continue;
        id.erase(0,start.size());
        std::smatch m;
        if (!std::regex_match(id,m,key)) continue;
        auto number=m[1].str();
        number.erase(0,number.find_first_not_of('0'));
        if (number.empty()) continue;
        if (number.size()<width) number.insert(0,width-number.size(),'0');
        auto& panel=panels[series+number];
        const auto value=lookup(row.at("textMapContentTextMapHash").dump());
        if (m[2]=="TITLE") panel.title=value;
        else panel.names.insert(value);
    }

    const std::regex markup(R"(<color=#([a-fA-F0-9]+)>)");
    std::map<std::string,std::set<std::string>> named,groups,owners;
    for (const auto& [id,panel]:panels) {
        if (panel.title.empty() || panel.names.size()>1) continue;
        std::smatch m;
        std::string group;
        if (std::regex_search(panel.title,m,markup)) group=m[1];
        if (panel.names.empty()) {
            if (!group.empty()) groups[group].insert(id);
            continue;
        }
        auto match=elements.find(*panel.names.begin());
        if (match==elements.end() || match->second.size()!=1) continue;
        const auto& token=*match->second.begin();
        if (!std::regex_match(token,std::regex("[A-Za-z]+"))) continue;
        named[token].insert(id);
        if (!group.empty()) owners[group].insert(token);
    }
    std::map<std::string,std::vector<std::string>> choices;
    for (const auto& [token,ids]:named) choices[token]={ids.rbegin(),ids.rend()};
    for (const auto& [group,ids]:groups) {
        const auto& tokens=owners[group];
        if (tokens.size()==1) choices[*tokens.begin()].push_back(*ids.rbegin());
        else if (tokens.empty() && ids.size()>1) choices["*"].push_back(*ids.rbegin());
    }
    std::string rows;
    for (const auto& [token,ids]:choices) {
        if (!rows.empty()) rows+=';';
        rows+=token+'=';
        for (const auto& id:ids) {
            if (rows.back()!='=') rows+=',';
            rows+=id;
        }
    }
    return {prefix,rows,named.empty() ? "no unique wish pickup/element joins" : ""};
}

inline WishFrames compile_wish_frames(const fs::path& metadata,const fs::path& data,const TextMaps& texts) {
    const auto excel=data/"_ExcelBinOutput";
    const EnglishText english(texts,data.parent_path()/"TextMap");
    auto lookup=[&](const std::string& hash){return english.shop_label(hash);};
    std::map<std::string,std::set<std::string>> elements;
    wish_avatar_styles(excel,[&](const std::string& hash,const std::string& token){
        if (auto name=lookup(hash); !name.empty()) elements[name].insert(token);
    });
    if (metadata.empty()) return {{},{},""};
    return wish_frames(read_json_optional(metadata.parent_path()/"stringliteral.json"),
                       read_json_optional(excel/"ManualTextMapConfigData.json"),elements,lookup);
}
}

#pragma endregion

