#include <array>
#include <cmath>
#include <nlohmann/json.hpp>

namespace studio {
using Point = std::array<float, 3>;
struct Cell { Point position, scale; };
template<class Emit>
void generate(const nlohmann::json& spec, Point tile_size, Emit emit) {
    const auto center = spec.at("floorCenter").get<Point>();
    const auto side = spec.at("side").get<float>();
    const auto span = spec.value("tileSpan", side);
    const auto grid = spec.at("tiles").get<unsigned>();
    if (!std::isfinite(side) || side <= 1 || side > 90 ||
        !std::isfinite(span) || span <= 1 || span > side || grid < 2 || grid > 44)
        throw std::runtime_error("");
    const auto pitch = span / float(grid);
    const auto gap = spec.value("tileGap", 0.012f);
    if (!std::isfinite(gap) || gap < 0 || gap >= pitch)
        throw std::runtime_error("");
    auto add = [&](std::string name, Point pos, Point scale, const char* color, bool solid) {
        for (unsigned i = 0; i < pos.size(); ++i) pos[i] += center[i];
        emit(name, Cell{pos,scale}, color, solid);
    };
    add("Floor", {0, -0.16f, 0}, {side, 0.32f, side}, "floorRgb", true);
    for (unsigned row=0; row<grid; ++row) for (unsigned col=0; col<grid; ++col) {
        const auto x = (float(col)+0.5f)*pitch - span/2;
        const auto z = (float(row)+0.5f)*pitch - span/2;
        add("Tile " + std::to_string(row+1) + "/" + std::to_string(col+1),
            {x,0,z}, {(pitch-gap)/tile_size[0],0.024f/tile_size[1],(pitch-gap)/tile_size[2]},
            (row+col)%2 ? "darkTileRgb" : "lightTileRgb", false);
    }
}
}

#ifdef UGC_ARCHIVE_CODEC

#include <google/protobuf/descriptor.pb.h>
#include <google/protobuf/dynamic_message.h>
#include <algorithm>
#include <bit>
#include <cmath>
#include <map>
#include <set>

namespace archive_scenery {

using Json = nlohmann::json;
using Fields = google::protobuf::UnknownFieldSet;
using Field = google::protobuf::UnknownField;

struct Schema {
    google::protobuf::FileDescriptorSet descriptor;

    explicit Schema(const std::string& data) {
        if (!descriptor.ParseFromString(data)) throw std::runtime_error("");
    }

    int field(std::string_view owner, std::string_view name) const {
        int number = 0;
        for (const auto& file : descriptor.file())
            for (const auto& message : file.message_type()) {
                if (message.name() != owner) continue;
                for (const auto& field : message.field()) {
                    if (field.name() != name) continue;
                    if (number) throw std::runtime_error("");
                    number = field.number();
                }
            }
        if (!number) throw std::runtime_error("");
        return number;
    }

    int value(std::string_view owner, std::string_view name) const {
        int number = 0;
        for (const auto& file : descriptor.file())
            for (const auto& type : file.enum_type()) {
                if (type.name() != owner) continue;
                for (const auto& item : type.value()) {
                    if (item.name() != name) continue;
                    if (number) throw std::runtime_error("");
                    number = item.number();
                }
            }
        if (number <= 0) throw std::runtime_error("");
        return number;
    }
};

inline void parse(Fields& fields, std::string_view data) {
    if (!fields.ParseFromArray(data.data(), static_cast<int>(data.size())))
        throw std::runtime_error("");
}

inline std::string serialize(const Fields& fields) {
    std::string result;
    if (!fields.SerializeToString(&result)) throw std::runtime_error("");
    return result;
}

inline const Field* get(const Fields& fields, int tag, Field::Type type, bool required = true) {
    const Field* found = nullptr;
    for (int index = 0; index < fields.field_count(); ++index) {
        const auto& field = fields.field(index);
        if (field.number() != tag) continue;
        if (field.type() != type || found) throw std::runtime_error("");
        found = &field;
    }
    if (!found && required) throw std::runtime_error("");
    return found;
}

inline Json preparation(const std::string& input, const Schema& schema) {
    using google::protobuf::FieldDescriptor;
    google::protobuf::DescriptorPool pool;
    std::vector<const google::protobuf::FileDescriptorProto*> pending;
    for (const auto& file : schema.descriptor.file()) pending.push_back(&file);
    while (!pending.empty()) {
        const auto removed = std::erase_if(pending, [&](const auto* file) {
            for (const auto& dependency : file->dependency())
                if (!pool.FindFileByName(dependency)) return false;
            if (!pool.BuildFile(*file)) throw std::runtime_error("");
            return true;
        });
        if (!removed) throw std::runtime_error("");
    }
    const google::protobuf::Descriptor* type = nullptr;
    for (const auto& file : schema.descriptor.file()) {
        const auto name = file.package().empty() ? "BeyondMD5Info" : file.package() + ".BeyondMD5Info";
        if (const auto* descriptor = pool.FindMessageTypeByName(name)) {
            if (type && type != descriptor) throw std::runtime_error("");
            type = descriptor;
        }
    }
    if (!type) throw std::runtime_error("");
    google::protobuf::DynamicMessageFactory factory(&pool);
    const std::unique_ptr<google::protobuf::Message> archive(factory.GetPrototype(type)->New());
    if (!archive->ParseFromString(input)) throw std::runtime_error("");
    const auto field = [](const google::protobuf::Message& message, std::string_view name) {
        const auto* hit = message.GetDescriptor()->FindFieldByName(std::string(name));
        if (!hit) throw std::runtime_error("");
        return hit;
    };
    const auto child = [&](const google::protobuf::Message& message, std::string_view name)
        -> const google::protobuf::Message& {
        const auto* item = field(message, name);
        if (item->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE || item->is_repeated() ||
            !message.GetReflection()->HasField(message, item))
            throw std::runtime_error("");
        return message.GetReflection()->GetMessage(message, item);
    };
    const auto& settings = child(child(*archive, "player_edit_info"), "panoramic_single_info");
    const auto& prep = child(settings, "panoramic_single_world_prepare_info");
    const auto* mode = field(settings, "post_beyond_world_prepare_show_data_avatar_type");
    const auto* flag = field(prep, "world_prepare_flag");
    const auto* ids = field(prep, "world_prepare_id_list");
    const auto* entries = field(prep, "panoramic_single_value_entry_list");
    const auto* reflection = prep.GetReflection();
    if (mode->cpp_type() != FieldDescriptor::CPPTYPE_ENUM || mode->is_repeated() ||
        flag->cpp_type() != FieldDescriptor::CPPTYPE_BOOL || flag->is_repeated() ||
        ids->cpp_type() != FieldDescriptor::CPPTYPE_UINT32 || !ids->is_repeated() ||
        entries->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE || !entries->is_repeated())
        throw std::runtime_error("");
    const auto* owned = mode->enum_type()->FindValueByName("PrimitiveAvatar");
    if (!owned || settings.GetReflection()->GetEnumValue(settings, mode) != owned->number())
        throw std::runtime_error("");
    Json values = Json::array(), allowed = Json::array();
    const auto read_uint = [&](const google::protobuf::Message& row, std::string_view name) {
        const auto* item = field(row, name);
        if (item->cpp_type() != FieldDescriptor::CPPTYPE_UINT32 || item->is_repeated())
            throw std::runtime_error("");
        return row.GetReflection()->GetUInt32(row, item);
    };
    for (int i = 0; i < reflection->FieldSize(prep, entries); ++i) {
        const auto& row = reflection->GetRepeatedMessage(prep, entries, i);
        values.push_back({{"key", read_uint(row, "key")}, {"value", read_uint(row, "value")}});
    }
    for (int i = 0; i < reflection->FieldSize(prep, ids); ++i)
        allowed.push_back(reflection->GetRepeatedUInt32(prep, ids, i));
    return Json{{"values", std::move(values)}, {"restricted", reflection->GetBool(prep, flag)},
                {"avatar_ids", std::move(allowed)}};
}

inline void replace_bytes(Fields& fields, int tag, const std::string& bytes) {
    for (int index = 0; index < fields.field_count(); ++index) {
        auto* field = fields.mutable_field(index);
        if (field->number() != tag) continue;
        field->set_length_delimited(bytes);
        return;
    }
    fields.AddLengthDelimited(tag, bytes);
}

inline void replace_number(Fields& fields, int tag, std::uint64_t number) {
    for (int index = 0; index < fields.field_count(); ++index) {
        auto* field = fields.mutable_field(index);
        if (field->number() != tag) continue;
        field->set_varint(number);
        return;
    }
    fields.AddVarint(tag, number);
}

struct Layout {
    const Schema& schema;
    const int guid = schema.field("EditDefinedDetail", "guid");
    const int model = schema.field("EditDefinedDetail", "beyond_current_phase_official_type_entry");
    const int asset = schema.field("BeyondCurrentPhaseOfficialTypeEntry", "beyond_official_entity_id");
    const int kind = schema.field("BeyondCurrentPhaseOfficialTypeEntry", "current_phase_official_type");
    const int detail = schema.field("EditDefinedDetail", "defined_detail_list");
    const int property = schema.field("DefinedDetail", "beyond_property_type");
    const std::uint64_t deployment_type = schema.value("BeyondPropertyType", "BeyondPropertyTypeDeployment");
    const std::uint64_t collision_type = schema.value("BeyondPropertyType", "BeyondPropertyTypeCollision");
    const std::uint64_t combat_type = schema.value("BeyondPropertyType", "BeyondPropertyTypeCombat");
    const std::uint64_t material_type = schema.value("BeyondPropertyType", "BeyondPropertyTypeModelColorMaterial");
    const int deployment = schema.field("DefinedDetail", "deployment_property");
    const int collision = schema.field("DefinedDetail", "collision_property");
    const int material = schema.field("DefinedDetail", "model_color_material_property");
    const std::array<int, 3> transforms{
        schema.field("DeploymentProperty", "pos"), schema.field("DeploymentProperty", "rot"),
        schema.field("DeploymentProperty", "vector3_info")
    };
    const std::array<int, 3> axes{
        schema.field("Vector3Info", "x"), schema.field("Vector3Info", "y"), schema.field("Vector3Info", "z")
    };
};

inline std::array<float, 3> read_vector(std::string_view bytes, const auto& layout) {
    Fields fields;
    parse(fields, bytes);
    std::array<float, 3> result{};
    for (unsigned axis = 0; axis < result.size(); ++axis) {
        const auto* field = get(fields, layout.axes[axis], Field::TYPE_FIXED32, false);
        if (field) result[axis] = std::bit_cast<float>(field->fixed32());
    }
    return result;
}

inline std::string encode_vector(const Json& value, const auto& layout) {
    const auto point = value.get<std::array<float, 3>>();
    Fields fields;
    for (unsigned axis = 0; axis < point.size(); ++axis) {
        if (!std::isfinite(point[axis])) throw std::runtime_error("");
        if (point[axis] != 0) fields.AddFixed32(layout.axes[axis], std::bit_cast<std::uint32_t>(point[axis]));
    }
    return serialize(fields);
}

inline std::string resize_studio(const std::string& input, const Schema& schema, const Json& before, const Json& after) {
    const auto geometry = [](const Json& arena) {
        const auto& spec=arena.at("studio");
        if (spec.contains("tileAsset") && spec.at("tileAsset")!=spec.at("asset"))
            throw std::runtime_error("");
        std::map<std::string,studio::Cell> result;
        studio::generate(spec,{1,1,1},[&](auto name,auto cell,auto,bool){result.emplace(name,cell);});
        return result;
    };
    const auto old=geometry(before), next=geometry(after);
    if (old.size()!=next.size() || before.at("studio").at("asset")!=after.at("studio").at("asset"))
        throw std::runtime_error("");
    struct Axes { std::array<int,3> axes; };
    const Axes axes{{schema.field("Vector3Info","x"),schema.field("Vector3Info","y"),schema.field("Vector3Info","z")}};
    const auto bytes=schema.field("BeyondMD5Info","beyond_md5_bytes");
    const auto art=schema.field("BeyondLocalizationFlagInfo","tilemap3_art_level_info");
    const auto placed=schema.field("Tilemap3ArtLevelInfo","edit_defined_detail_list");
    const auto prop=schema.field("EditDefinedDetail","defined_detail_list");
    const auto deployment=schema.field("DefinedDetail","deployment_property");
    const auto pos=schema.field("DeploymentProperty","pos"),scale=schema.field("DeploymentProperty","scale");
    const auto nested=[](const Fields& fields,int tag){return get(fields,tag,Field::TYPE_LENGTH_DELIMITED)->length_delimited();};
    const auto equal=[](studio::Point a,studio::Point b){
        for(unsigned i=0;i<a.size();++i)if(!std::isfinite(a[i])||std::abs(a[i]-b[i])>0.0001f)return false;
        return true;
    };
    Fields wrapper,scene,items;
    parse(wrapper,input);parse(scene,nested(wrapper,bytes));parse(items,nested(scene,art));
    std::set<std::string> seen;
    for (int i=0;i<items.field_count();++i) {
        auto* row=items.mutable_field(i);
        if (row->number()!=placed || row->type()!=Field::TYPE_LENGTH_DELIMITED) continue;
        Fields item;parse(item,row->length_delimited());
        for(int j=0;j<item.field_count();++j){
            auto* part=item.mutable_field(j);
            if(part->number()!=prop || part->type()!=Field::TYPE_LENGTH_DELIMITED) continue;
            Fields detail,body;parse(detail,part->length_delimited());
            if(!get(detail,deployment,Field::TYPE_LENGTH_DELIMITED,false))continue;
            parse(body,nested(detail,deployment));
            const auto p=read_vector(nested(body,pos),axes), s=read_vector(nested(body,scale),axes);
            for(const auto& [name,cell]:old){
                if(!equal(p,cell.position)||!equal(s,cell.scale))continue;
                if(!seen.insert(name).second)throw std::runtime_error("");
                replace_bytes(body,pos,encode_vector(next.at(name).position,axes));
                replace_bytes(body,scale,encode_vector(next.at(name).scale,axes));
                replace_bytes(detail,deployment,serialize(body));
                part->set_length_delimited(serialize(detail));
                row->set_length_delimited(serialize(item));
            }
        }
    }
    for(const auto& [name,_]:old)if(!seen.contains(name))throw std::runtime_error("");
    replace_bytes(scene,art,serialize(items));replace_bytes(wrapper,bytes,serialize(scene));
    return serialize(wrapper);
}

inline Json gadget_options(const std::string& bytes, const Schema& schema, std::uint32_t placement) {
    const Layout layout{schema};
    const auto unpack = [](Fields& result, const Fields& parent, int tag) {
        parse(result, get(parent, tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    };
    Fields wrapper, edit, placed, model, gadget, item, options, data, deployment_property, deployment;
    parse(wrapper, bytes);
    unpack(edit, wrapper, schema.field("BeyondMD5Info", "player_edit_info"));
    const auto find = [](Fields& result, const Fields& parent, int tag, int id_tag, std::uint32_t id) {
        for (int i = 0; i < parent.field_count(); ++i) {
            const auto& entry = parent.field(i);
            if (entry.number() != tag || entry.type() != Field::TYPE_LENGTH_DELIMITED) continue;
            Fields candidate;
            parse(candidate, entry.length_delimited());
            const auto* key = get(candidate, id_tag, Field::TYPE_VARINT, false);
            if (!key || key->varint() != id) continue;
            if (!result.empty()) throw std::runtime_error("");
            result.Swap(&candidate);
        }
        if (result.empty()) throw std::runtime_error("");
    };
    find(placed, edit, schema.field("PlayerEditInfo", "edit_defined_detail_list"), layout.guid, placement);
    unpack(model, placed, layout.model);
    find(deployment_property, placed, layout.detail, layout.property, layout.deployment_type);
    unpack(deployment, deployment_property, layout.deployment);
    const auto scale = read_vector(
        get(deployment, layout.transforms[2], Field::TYPE_LENGTH_DELIMITED)->length_delimited(), layout);
    if (!std::ranges::all_of(scale, [](float value) { return std::isfinite(value) && value > 0; }))
        throw std::runtime_error("");
    if (get(model, layout.kind, Field::TYPE_VARINT)->varint() !=
        schema.value("CurrentPhaseOfficialType", "CurrentPhaseOfficialType_Custom"))
        throw std::runtime_error("");
    const auto prefab = get(model, layout.asset, Field::TYPE_VARINT)->varint();
    if (!prefab || prefab > UINT32_MAX) throw std::runtime_error("");
    find(gadget, edit, schema.field("PlayerEditInfo", "trifle_gadget_list"),
         schema.field("TrifleGadget", "prefab_id"), static_cast<std::uint32_t>(prefab));
    unpack(item, gadget, schema.field("TrifleGadget", "item"));
    const auto component_tag = schema.field("BeyondMonsterTemplateDetail", "inconsistent_number_combat_info_filter_comp_detail_list");
    const auto component_type = schema.field("InconsistentNumberCombatInfoFilterCompDetail", "comp_type");
    find(options, item, component_tag, component_type, schema.value("CompType", "BeyondCompTypeOption"));
    unpack(data, options, schema.field("InconsistentNumberCombatInfoFilterCompDetail", "option_comp"));
    get(data, schema.field("OptionCompParam", "reliable_detail_list"), Field::TYPE_LENGTH_DELIMITED);
    const auto row_tag = schema.field("OptionCompParam", "option_list");
    const auto index_tag = schema.field("ReliableInfo", "index");
    const auto label_tag = schema.field("ReliableInfo", "name");
    const auto active_tag = schema.field("ReliableInfo", "is_active");
    Json rows = Json::array();
    std::set<std::uint64_t> indices;
    for (int i = 0; i < data.field_count(); ++i) {
        const auto& entry = data.field(i);
        if (entry.number() != row_tag || entry.type() != Field::TYPE_LENGTH_DELIMITED) continue;
        Fields row;
        parse(row, entry.length_delimited());
        const auto index = get(row, index_tag, Field::TYPE_VARINT)->varint();
        const auto& title = get(row, label_tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited();
        const auto* active = get(row, active_tag, Field::TYPE_VARINT, false);
        if (index == 0 || index > INT32_MAX || !indices.insert(index).second || title.empty() || title.size() > 128)
            throw std::runtime_error("");
        rows.push_back({{"index", index}, {"title", title}, {"active", active && active->varint() != 0}});
    }
    if (rows.empty()) throw std::runtime_error("");
    return {{"prefab", prefab}, {"placement", placement}, {"scale", scale}, {"rows", rows}};
}

inline std::string rebind_gadget_model(const std::string& bytes, const Schema& schema,
                                       std::uint32_t placement, std::uint32_t model) {
    const auto binding = gadget_options(bytes, schema, placement);
    const auto prefab = binding.at("prefab").get<std::uint32_t>();
    const auto edit_tag = schema.field("BeyondMD5Info", "player_edit_info");
    const auto template_tag = schema.field("PlayerEditInfo", "trifle_gadget_list");
    const auto prefab_tag = schema.field("TrifleGadget", "prefab_id");
    const auto item_tag = schema.field("TrifleGadget", "item");
    const auto model_template_tag = schema.field("BeyondMonsterTemplateDetail", "beyond_gadget_template");
    const auto model_tag = schema.field("BeyondGadgetTemplate", "deactive_gadget");
    const auto model_id_tag = schema.field("DeactiveGadget", "gadget_id");
    const auto unpack = [](Fields& child, const Fields& parent, int tag) {
        parse(child, get(parent, tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    };
    Fields wrapper, edit;
    parse(wrapper, bytes);
    unpack(edit, wrapper, edit_tag);
    for (int i = 0; i < edit.field_count(); ++i) {
        auto* entry = edit.mutable_field(i);
        if (entry->number() != template_tag || entry->type() != Field::TYPE_LENGTH_DELIMITED) continue;
        Fields gadget, item, model_template, model_body;
        parse(gadget, entry->length_delimited());
        const auto* key = get(gadget, prefab_tag, Field::TYPE_VARINT, false);
        if (!key || key->varint() != prefab) continue;
        unpack(item, gadget, item_tag);
        unpack(model_template, item, model_template_tag);
        unpack(model_body, model_template, model_tag);
        replace_number(model_body, model_id_tag, model);
        replace_bytes(model_template, model_tag, serialize(model_body));
        replace_bytes(item, model_template_tag, serialize(model_template));
        replace_bytes(gadget, item_tag, serialize(item));
        entry->set_length_delimited(serialize(gadget));
        replace_bytes(wrapper, edit_tag, serialize(edit));
        return serialize(wrapper);
    }
    throw std::runtime_error("");
}

inline std::string revise_gadget_options(const std::string& input, const Schema& schema,
                                        const std::string& reference, std::uint32_t gadget_id,
                                        const std::vector<std::string>& names,
                                        const Json* furniture = nullptr,
                                        std::uint32_t donor_id = 0) {
    if (!gadget_id || names.empty() || names.size() > 8)
        throw std::runtime_error("");
    for (const auto& name : names) {
        if (name.empty() || name.size() > 128)
            throw std::runtime_error("");
    }

    const auto edit_tag = schema.field("BeyondMD5Info", "player_edit_info");
    const auto template_tag = schema.field("PlayerEditInfo", "trifle_gadget_list");
    const auto item_tag = schema.field("TrifleGadget", "item");
    const auto prefab_tag = schema.field("TrifleGadget", "prefab_id");
    const auto component_tag = schema.field("BeyondMonsterTemplateDetail", "inconsistent_number_combat_info_filter_comp_detail_list");
    const auto component_type = schema.field("InconsistentNumberCombatInfoFilterCompDetail", "comp_type");
    const auto option_kind = schema.value("CompType", "BeyondCompTypeOption");
    const auto option_tag = schema.field("InconsistentNumberCombatInfoFilterCompDetail", "option_comp");
    const auto option_row_tag = schema.field("OptionCompParam", "option_list");
    const auto option_volume = schema.field("OptionCompParam", "reliable_detail_list");
    const auto index_tag = schema.field("ReliableInfo", "index");
    const auto name_tag = schema.field("ReliableInfo", "name");
    const auto active_tag = schema.field("ReliableInfo", "is_active");
    const auto unpack = [&](Fields& child, const Fields& parent, int tag) {
        parse(child, get(parent, tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    };
    const auto is_option = [&](const Fields& component) {
        const auto* type = get(component, component_type, Field::TYPE_VARINT, false);
        return type && type->varint() == option_kind;
    };

    Fields base_component, base_options, base_row, base_gadget;
    Fields donor_wrapper, donor_edit;
    const bool same_archive = input == reference;
    parse(donor_wrapper, reference);
    unpack(donor_edit, donor_wrapper, edit_tag);
    for (int i = 0; i < donor_edit.field_count(); ++i) {
        const auto& entry = donor_edit.field(i);
        if (entry.number() != template_tag || entry.type() != Field::TYPE_LENGTH_DELIMITED) continue;
        Fields gadget, item;
        parse(gadget, entry.length_delimited());
        if (same_archive || donor_id) {
            const auto* id = get(gadget, prefab_tag, Field::TYPE_VARINT, false);
            if (!id || id->varint() != (donor_id ? donor_id : gadget_id)) continue;
        }
        unpack(item, gadget, item_tag);
        for (int j = 0; j < item.field_count(); ++j) {
            const auto& component = item.field(j);
            if (component.number() != component_tag || component.type() != Field::TYPE_LENGTH_DELIMITED) continue;
            Fields data;
            parse(data, component.length_delimited());
            if (!is_option(data)) continue;
            if (!base_component.empty())
                throw std::runtime_error("");
            base_gadget.MergeFrom(gadget);
            base_component.MergeFrom(data);
            unpack(base_options, data, option_tag);
            for (int k = 0; k < base_options.field_count(); ++k) {
                const auto& field = base_options.field(k);
                if (field.number() == option_row_tag && field.type() == Field::TYPE_LENGTH_DELIMITED && base_row.empty())
                    parse(base_row, field.length_delimited());
            }
        }
    }
    bool has_volume = false;
    for (int i = 0; i < base_options.field_count(); ++i) {
        const auto& field = base_options.field(i);
        has_volume |= field.number() == option_volume && field.type() == Field::TYPE_LENGTH_DELIMITED;
    }
    if (!has_volume || base_row.empty())
        throw std::runtime_error("");
    base_options.DeleteByNumber(option_row_tag);
    for (std::size_t i = 0; i < names.size(); ++i) {
        Fields row;
        row.MergeFrom(base_row);
        replace_number(row, index_tag, i + 1);
        replace_bytes(row, name_tag, names[i]);
        replace_number(row, active_tag, 1);
        base_options.AddLengthDelimited(option_row_tag, serialize(row));
    }
    replace_bytes(base_component, option_tag, serialize(base_options));

    Fields wrapper, edit;
    parse(wrapper, input);
    unpack(edit, wrapper, edit_tag);
    int matches = 0;
    for (int i = 0; i < edit.field_count(); ++i) {
        auto* entry = edit.mutable_field(i);
        if (entry->number() != template_tag || entry->type() != Field::TYPE_LENGTH_DELIMITED) continue;
        Fields gadget, item;
        parse(gadget, entry->length_delimited());
        const auto* prefab = get(gadget, prefab_tag, Field::TYPE_VARINT, false);
        if (!prefab || prefab->varint() != gadget_id) continue;
        ++matches;
        unpack(item, gadget, item_tag);
        for (int j = item.field_count() - 1; j >= 0; --j) {
            const auto& component = item.field(j);
            if (component.number() != component_tag || component.type() != Field::TYPE_LENGTH_DELIMITED) continue;
            Fields data;
            parse(data, component.length_delimited());
            if (is_option(data)) item.DeleteSubrange(j, 1);
        }
        item.AddLengthDelimited(component_tag, serialize(base_component));
        replace_bytes(gadget, item_tag, serialize(item));
        entry->set_length_delimited(serialize(gadget));
    }
    if (furniture) {
        if (matches) throw std::runtime_error("");
        const Layout layout{schema};
        const auto placed_tag = schema.field("PlayerEditInfo", "edit_defined_detail_list");
        const auto placed_id = furniture->at("placement").get<std::uint32_t>();
        if (!placed_id || placed_id == gadget_id)
            throw std::runtime_error("");
        for (int i = 0; i < edit.field_count(); ++i) {
            const auto& entry = edit.field(i);
            if (entry.number() != placed_tag || entry.type() != Field::TYPE_LENGTH_DELIMITED) continue;
            Fields placed;
            parse(placed, entry.length_delimited());
            const auto* id = get(placed, layout.guid, Field::TYPE_VARINT, false);
            if (id && id->varint() == placed_id)
                throw std::runtime_error("");
        }

        Fields gadget_item, gadget_template, gadget_model;
        unpack(gadget_item, base_gadget, item_tag);
        const auto gadget_template_tag = schema.field("BeyondMonsterTemplateDetail", "beyond_gadget_template");
        const auto gadget_model_tag = schema.field("BeyondGadgetTemplate", "deactive_gadget");
        unpack(gadget_template, gadget_item, gadget_template_tag);
        unpack(gadget_model, gadget_template, gadget_model_tag);
        const auto model_id = furniture->at("beyond_model").get<std::uint32_t>();
        if (!model_id) throw std::runtime_error("");
        replace_number(gadget_model, schema.field("DeactiveGadget", "gadget_id"), model_id);
        replace_bytes(gadget_template, gadget_model_tag, serialize(gadget_model));

        const std::set<std::uint64_t> retained{
            layout.deployment_type,
            static_cast<std::uint64_t>(schema.value("BeyondPropertyType", "BeyondPropertyTypeDefaultBorn")),
            static_cast<std::uint64_t>(schema.value("BeyondPropertyType", "BeyondPropertyTypeModelVisibility")),
        };
        const auto detail_tag = schema.field("BeyondMonsterTemplateDetail", "defined_detail_list");
        for (int i = gadget_item.field_count() - 1; i >= 0; --i) {
            const auto& entry = gadget_item.field(i);
            if (entry.number() == component_tag) {
                gadget_item.DeleteSubrange(i, 1);
            } else if (entry.number() == detail_tag) {
                Fields detail;
                parse(detail, entry.length_delimited());
                const auto* kind = get(detail, layout.property, Field::TYPE_VARINT, false);
                if (!kind || !retained.contains(kind->varint())) gadget_item.DeleteSubrange(i, 1);
            }
        }
        gadget_item.AddLengthDelimited(component_tag, serialize(base_component));
        replace_bytes(gadget_item, gadget_template_tag, serialize(gadget_template));
        replace_bytes(base_gadget, item_tag, serialize(gadget_item));
        replace_number(base_gadget, prefab_tag, gadget_id);
        edit.AddLengthDelimited(template_tag, serialize(base_gadget));

        Fields placed, model, property, deployment;
        model.AddVarint(layout.kind, schema.value("CurrentPhaseOfficialType", "CurrentPhaseOfficialType_Custom"));
        model.AddVarint(layout.asset, gadget_id);
        deployment.AddLengthDelimited(layout.transforms[0], encode_vector(furniture->at("position"), layout));
        deployment.AddLengthDelimited(layout.transforms[1], encode_vector(furniture->at("rotation"), layout));
        deployment.AddLengthDelimited(layout.transforms[2], encode_vector(Json::array({1, 1, 1}), layout));
        property.AddVarint(layout.property, layout.deployment_type);
        property.AddLengthDelimited(layout.deployment, serialize(deployment));
        placed.AddVarint(layout.guid, placed_id);
        placed.AddLengthDelimited(layout.model, serialize(model));
        placed.AddLengthDelimited(layout.detail, serialize(property));
        edit.AddLengthDelimited(placed_tag, serialize(placed));
        ++matches;
    }
    if (matches != 1) throw std::runtime_error("");
    replace_bytes(wrapper, edit_tag, serialize(edit));
    return serialize(wrapper);
}

inline Json allocate_option_console(const std::string& input, const Schema& schema,
                                    std::uint32_t donor_placement) {
    const Layout layout{schema};
    const auto edit_tag = schema.field("BeyondMD5Info", "player_edit_info");
    const auto prefab_list = schema.field("PlayerEditInfo", "trifle_gadget_list");
    const auto prefab_id = schema.field("TrifleGadget", "prefab_id");
    const auto placement_list = schema.field("PlayerEditInfo", "edit_defined_detail_list");
    const auto donor = gadget_options(input, schema, donor_placement);
    Fields wrapper, edit;
    parse(wrapper, input);
    parse(edit, get(wrapper, edit_tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    std::set<std::uint64_t> occupied;
    for (int i = 0; i < edit.field_count(); ++i) {
        const auto& entry = edit.field(i);
        if (entry.type() != Field::TYPE_LENGTH_DELIMITED) continue;
        if (entry.number() != prefab_list && entry.number() != placement_list) continue;
        Fields object;
        parse(object, entry.length_delimited());
        const auto id = get(object, entry.number() == prefab_list ? prefab_id : layout.guid, Field::TYPE_VARINT, false);
        if (id) occupied.insert(id->varint());
    }
    const auto allocate = [&](std::uint32_t base) {
        std::uint64_t id = base;
        do { ++id; } while (occupied.contains(id));
        if (id > UINT32_MAX) throw std::runtime_error("");
        occupied.insert(id);
        return id;
    };
    return Json{{"prefab", allocate(donor.at("prefab").get<std::uint32_t>())},
                {"placement", allocate(donor_placement)}};
}

inline void apply_placement(Fields& native, const Json& placement, const Json& baseline, const Layout& layout,
                            bool normalize_transform = false) {
    const auto& schema = layout.schema;
    Fields model;
    parse(model, get(native, layout.model, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    if (get(model, layout.kind, Field::TYPE_VARINT, false) ||
        get(model, layout.asset, Field::TYPE_VARINT)->varint() != baseline.at("asset"))
        throw std::runtime_error("");
    replace_number(model, layout.asset, placement.at("asset"));
    replace_bytes(native, layout.model, serialize(model));
    replace_number(native, layout.guid, placement.at("id"));

    unsigned transformations = 0, collisions = 0;
    for (int index = 0; index < native.field_count(); ++index) {
        auto* field = native.mutable_field(index);
        if (field->number() != layout.detail || field->type() != Field::TYPE_LENGTH_DELIMITED) continue;
        Fields property, body;
        parse(property, field->length_delimited());
        const auto type = get(property, layout.property, Field::TYPE_VARINT)->varint();
        if (type == layout.deployment_type) {
            parse(body, get(property, layout.deployment, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
            const std::array<std::string_view, 3> keys{"position", "rotation", "scale"};
            for (unsigned item = 0; item < keys.size(); ++item) {
                const auto tag = layout.transforms[item];
                if (read_vector(get(body, tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited(), layout) !=
                    baseline.at(keys[item]).get<std::array<float, 3>>())
                    throw std::runtime_error("");
                if (normalize_transform || placement.at(keys[item]) != baseline.at(keys[item]))
                    replace_bytes(body, tag, encode_vector(placement.at(keys[item]), layout));
            }
            replace_bytes(property, layout.deployment, serialize(body));
            ++transformations;
        } else if (type == layout.collision_type) {
            parse(body, get(property, layout.collision, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
            const auto active = schema.field("CollisionProperty", "is_active");
            const auto flag = schema.field("CollisionProperty", "flag");
            const auto* enabled = get(body, active, Field::TYPE_VARINT, false);
            if (bool(enabled && enabled->varint()) != baseline.at("solid").get<bool>())
                throw std::runtime_error("");
            if (placement.at("solid") != baseline.at("solid")) {
                body.DeleteByNumber(active);
                body.DeleteByNumber(flag);
                if (placement.at("solid").get<bool>()) {
                    body.AddVarint(active, 1);
                    body.AddVarint(flag, 1);
                }
            }
            replace_bytes(property, layout.collision, serialize(body));
            ++collisions;
        } else if (type == layout.material_type) {
            const auto color_tag = [&](std::string_view key) {
                return schema.field("ModelColorMaterialProperty", key);
            };
            parse(body, get(property, layout.material, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
            if (!baseline.contains("argb") ||
                get(body, color_tag("model_id"), Field::TYPE_VARINT)->varint() != baseline.at("argb"))
                throw std::runtime_error("");
            if (baseline.contains("surface")) {
                const auto& surface = baseline.at("surface");
                for (const auto& [key, field] : {std::pair{"metallic", "model_rate"},
                                                std::pair{"smoothness", "model_scale"}}) {
                    const auto value = get(body, color_tag(field), Field::TYPE_FIXED32)->fixed32();
                    if (value != std::bit_cast<std::uint32_t>(surface.at(key).get<float>()))
                        throw std::runtime_error("");
                }
            }
            native.DeleteSubrange(index--, 1);
            continue;
        }
        field->set_length_delimited(serialize(property));
    }
    if (transformations != 1 || collisions != 1)
        throw std::runtime_error("");
    if (!normalize_transform && placement.contains("argb")) {
        const auto tag = [&](std::string_view key) { return schema.field("ModelColorMaterialProperty", key); };
        Fields property, color;
        property.AddVarint(layout.property, layout.material_type);
        color.AddVarint(tag("model_state_flag"), 1);
        color.AddVarint(tag("model_id"), placement.at("argb"));
        color.AddFixed32(tag("model_ratio"), std::bit_cast<std::uint32_t>(placement.at("opacity").get<float>()));
        color.AddVarint(tag("model_num"), placement.at("rgb"));
        const auto override_blend = schema.value("EntityType", "BeyondModelColorMaterialBlendOverride");
        color.AddVarint(tag("blend_mode"), override_blend);
        if (const auto surface = placement.find("surface"); surface != placement.end()) {
            for (const auto& [key, field] : {std::pair{"metallic", "model_rate"},
                                            std::pair{"smoothness", "model_scale"}}) {
                const auto percent = surface->at(key).get<float>();
                if (!std::isfinite(percent) || percent < 0 || percent > 100)
                    throw std::runtime_error("");
                color.AddFixed32(tag(field), std::bit_cast<std::uint32_t>(percent));
            }
            color.AddVarint(tag("entity_type"), override_blend);
        }
        property.AddLengthDelimited(layout.material, serialize(color));
        native.AddLengthDelimited(layout.detail, serialize(property));
    }
}

inline std::string revise(const std::string& input, const Schema& schema, const Json& baseline, const Json& replacement) {
    const Layout layout{schema};
    Fields wrapper, scene, placements;
    const auto bytes = schema.field("BeyondMD5Info", "beyond_md5_bytes");
    const auto tilemap = schema.field("BeyondLocalizationFlagInfo", "tilemap3_trifle_gadget_info");
    const auto placed = schema.field("Tilemap3TrifleGadgetInfo", "edit_defined_detail_list");
    parse(wrapper, input);
    parse(scene, get(wrapper, bytes, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    parse(placements, get(scene, tilemap, Field::TYPE_LENGTH_DELIMITED)->length_delimited());

    std::map<std::uint64_t, const Json*> old;
    std::map<std::uint64_t, std::string> donors;
    for (const auto& cell : baseline) {
        if (!old.emplace(cell.at("id"), &cell).second)
            throw std::runtime_error("");
    }
    std::set<std::uint64_t> unmanaged;
    std::set<int> managed_indices;
    for (int index = 0; index < placements.field_count(); ++index) {
        const auto& field = placements.field(index);
        if (field.number() == placed && field.type() == Field::TYPE_LENGTH_DELIMITED) {
            Fields item;
            parse(item, field.length_delimited());
            const auto id = get(item, layout.guid, Field::TYPE_VARINT)->varint();
            if (const auto previous = old.find(id); previous != old.end()) {
                apply_placement(item, *previous->second, *previous->second, layout);
                if (!donors.emplace(id, field.length_delimited()).second)
                    throw std::runtime_error("");
                managed_indices.insert(index);
                continue;
            }
            unmanaged.insert(id);
        }
    }
    if (donors.empty() || donors.size() != old.size())
        throw std::runtime_error("");
    if (baseline == replacement) return input;

    const auto& reference = *old.begin()->second;
    const auto default_shape = [&] {
        std::string expected;
        for (const auto& [id, blob] : donors) {
            Fields normalized;
            parse(normalized, blob);
            apply_placement(normalized, reference, *old.at(id), layout, true);
            for (int index = normalized.field_count() - 1; index >= 0; --index) {
                const auto& field = normalized.field(index);
                if (field.number() != layout.detail || field.type() != Field::TYPE_LENGTH_DELIMITED) continue;
                Fields property;
                parse(property, field.length_delimited());
                if (get(property, layout.property, Field::TYPE_VARINT)->varint() == layout.combat_type)
                    normalized.DeleteSubrange(index, 1);
            }
            const auto shape = serialize(normalized);
            if (expected.empty()) expected = shape;
            else if (expected != shape)
                throw std::runtime_error("");
        }
        return expected;
    }();
    Fields new_rows;
    std::set<std::uint64_t> added;
    for (const auto& cell : replacement) {
        const auto id = cell.at("id").get<std::uint64_t>();
        if (!added.insert(id).second || unmanaged.contains(id))
            throw std::runtime_error("");
        Fields item;
        if (const auto donor = donors.find(id); donor != donors.end() && cell == *old.at(id)) {
            parse(item, donor->second);
        } else {
            parse(item, default_shape);
            auto uncolored = reference;
            uncolored.erase("argb");
            apply_placement(item, cell, uncolored, layout);
        }
        new_rows.AddLengthDelimited(placed, serialize(item));
    }
    Fields revised;
    for (int index = 0; index < placements.field_count(); ++index) {
        if (index == *managed_indices.begin()) revised.MergeFrom(new_rows);
        if (!managed_indices.contains(index)) revised.AddField(placements.field(index));
    }
    replace_bytes(scene, tilemap, serialize(revised));
    replace_bytes(wrapper, bytes, serialize(scene));
    return serialize(wrapper);
}
inline std::string revise_script(const std::string& input, const Schema& schema, std::string_view name,
                                 const std::string& baseline, const std::string& source) {
    if (name.empty() || baseline.empty() || source.empty())
        throw std::runtime_error("");
    const auto payload = schema.field("BeyondMD5Info", "beyond_md5_bytes");
    const auto scripts_tag = schema.field("BeyondLocalizationFlagInfo", "lost_entry");
    const auto entry_tag = schema.field("LostEntry", "lost_beyond_extend_info_list");
    const auto name_tag = schema.field("LostBeyondExtendInfo", "lost_str");
    const auto source_tag = schema.field("LostBeyondExtendInfo", "beyond_extend_bytes");

    Fields archive, scene, scripts;
    parse(archive, input);
    parse(scene, get(archive, payload, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    parse(scripts, get(scene, scripts_tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited());
    unsigned match_count = 0;
    bool changed = false;
    for (int index = 0; index < scripts.field_count(); ++index) {
        auto* field = scripts.mutable_field(index);
        if (field->number() != entry_tag || field->type() != Field::TYPE_LENGTH_DELIMITED) continue;
        Fields entry;
        parse(entry, field->length_delimited());
        const auto* label = get(entry, name_tag, Field::TYPE_LENGTH_DELIMITED, false);
        if (!label || label->length_delimited() != name) continue;
        ++match_count;
        const auto& old_source = get(entry, source_tag, Field::TYPE_LENGTH_DELIMITED)->length_delimited();
        const auto offset = old_source.find(baseline);
        if (offset == std::string::npos || old_source.find(baseline, offset + 1) != std::string::npos)
            throw std::runtime_error("");
        if (baseline == source) continue;
        auto replacement = std::string(old_source);
        replacement.replace(offset, baseline.size(), source);
        replace_bytes(entry, source_tag, replacement);
        field->set_length_delimited(serialize(entry));
        changed = true;
    }
    if (match_count != 1)
        throw std::runtime_error("");
    if (!changed) return input;
    replace_bytes(scene, scripts_tag, serialize(scripts));
    replace_bytes(archive, payload, serialize(scene));
    return serialize(archive);
}
}
#include <lz4.h>
#include <lz4frame.h>
#include <google/protobuf/unknown_field_set.h>
#include <nlohmann/json.hpp>
#include <openssl/evp.h>

#include <array>
#include <charconv>
#include <cstdint>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>

namespace {

std::size_t checked(std::size_t result) {
    if (LZ4F_isError(result)) throw std::runtime_error("");
    return result;
}

std::string read_file(const std::filesystem::path& path, std::size_t limit) {
    const auto size = std::filesystem::file_size(path);
    if (size > limit) throw std::runtime_error("");
    std::ifstream input(path, std::ios::binary);
    input.exceptions(std::ios::failbit | std::ios::badbit);
    std::string bytes(size, '\0');
    input.read(bytes.data(), bytes.size());
    return bytes;
}

std::string compress_frame(std::string_view payload, std::string_view signature) {
    if (payload.empty()) throw std::runtime_error("");

    LZ4F_preferences_t preferences{};
    preferences.frameInfo.contentSize = payload.size();
    std::string result{signature};
    result.resize(signature.size() + checked(LZ4F_compressFrameBound(payload.size(), &preferences)));
    const auto length = checked(LZ4F_compressFrame(
        result.data() + signature.size(), result.size() - signature.size(),
        payload.data(), payload.size(), &preferences));
    result.resize(signature.size() + length);
    return result;
}

std::string decompress_frame(std::string_view bytes, std::string_view signature, std::size_t output_limit) {
    if (!bytes.starts_with(signature)) throw std::runtime_error("");
    bytes.remove_prefix(signature.size());

    LZ4F_dctx* raw = nullptr;
    checked(LZ4F_createDecompressionContext(&raw, LZ4F_VERSION));
    const std::unique_ptr<LZ4F_dctx, decltype(&LZ4F_freeDecompressionContext)> decoder(
        raw, LZ4F_freeDecompressionContext);

    std::size_t header_size = bytes.size();
    LZ4F_frameInfo_t info{};
    checked(LZ4F_getFrameInfo(decoder.get(), &info, bytes.data(), &header_size));
    if (info.frameType != LZ4F_frame || info.dictID != 0)
        throw std::runtime_error("");
    if (info.contentSize > output_limit)
        throw std::runtime_error("");
    bytes.remove_prefix(header_size);

    std::string result;
    std::array<char, 65536> chunk;
    std::size_t hint;
    do {
        if (bytes.empty()) throw std::runtime_error("");
        auto read = bytes.size();
        auto written = chunk.size();
        hint = checked(LZ4F_decompress(decoder.get(), chunk.data(), &written, bytes.data(), &read, nullptr));
        if (written > output_limit - result.size())
            throw std::runtime_error("");
        if (hint != 0 && read == 0 && written == 0)
            throw std::runtime_error("");
        result.append(chunk.data(), written);
        bytes.remove_prefix(read);
    } while (hint != 0);

    if (!bytes.empty()) throw std::runtime_error("");
    if (result.empty()) throw std::runtime_error("");
    return result;
}

std::uint64_t positive_integer(std::string_view argument) {
    std::uint64_t value = 0;
    const auto result = std::from_chars(argument.data(), argument.data() + argument.size(), value);
    if (result.ec != std::errc{} || result.ptr != argument.data() + argument.size() || value == 0)
        throw std::runtime_error("");
    return value;
}

std::string digest(std::string_view input, const EVP_MD* algorithm) {
    std::array<unsigned char, EVP_MAX_MD_SIZE> bytes{};
    unsigned int size = 0;
    if (EVP_Digest(input.data(), input.size(), bytes.data(), &size, algorithm, nullptr) != 1)
        throw std::runtime_error("");
    constexpr std::string_view hex = "0123456789ABCDEF";
    std::string result;
    result.reserve(size * 2);
    for (unsigned i = 0; i < size; ++i) {
        result += hex[bytes[i] >> 4];
        result += hex[bytes[i] & 0x0f];
    }
    return result;
}

std::string stamp_archive(const std::string& bytes, const std::filesystem::path& profile,
                          std::uint64_t guid, std::uint64_t revision) {
    const auto bindings = nlohmann::json::parse(read_file(profile, 64 * 1024));
    if (bindings.at("schema") != "mizuki.beyond-archive-bindings/2")
        throw std::runtime_error("");
    const auto& publication = bindings.at("publication");
    const int guid_tag = publication.at("guid_tag");
    const int revision_tag = publication.at("revision_tag");
    if (guid_tag <= 0 || guid_tag > 0x1fffffff || revision_tag <= 0 ||
        revision_tag > 0x1fffffff || guid_tag == revision_tag || revision > UINT32_MAX)
        throw std::runtime_error("");

    using google::protobuf::UnknownField;
    google::protobuf::UnknownFieldSet message;
    if (!message.ParseFromString(bytes) || message.empty())
        throw std::runtime_error("");
    google::protobuf::UnknownFieldSet stamped;
    const auto stamp = [&](int tag, std::uint64_t value) {
        int count = 0;
        for (int i = 0; i < message.field_count(); ++i) {
            const auto& field = message.field(i);
            if (field.number() != tag) continue;
            if (field.type() != UnknownField::TYPE_VARINT || ++count > 1)
                throw std::runtime_error("");
        }
        message.DeleteByNumber(tag);
        stamped.AddVarint(tag, value);
    };
    if (guid_tag < revision_tag) {
        stamp(guid_tag, guid);
        stamp(revision_tag, revision);
    } else {
        stamp(revision_tag, revision);
        stamp(guid_tag, guid);
    }
    stamped.MergeFrom(message);
    std::string output;
    if (!stamped.SerializeToString(&output))
        throw std::runtime_error("");
    return output;
}

}

int main(int argc, char** argv) try {
    if (argc < 2)
        throw std::runtime_error("");
    const std::string_view operation = argv[1];
    if (operation == "rebind-gadget-model") {
        if (argc != 7)
            throw std::runtime_error("");
        if (std::filesystem::exists(argv[6])) throw std::runtime_error("");
        constexpr std::size_t limit = 128 * 1024 * 1024;
        const archive_scenery::Schema schema(read_file(argv[2], limit));
        const auto placement = positive_integer(argv[3]);
        const auto model = positive_integer(argv[4]);
        if (placement > UINT32_MAX || model > UINT32_MAX)
            throw std::runtime_error("");
        const auto output = archive_scenery::rebind_gadget_model(read_file(argv[5], limit), schema,
            static_cast<std::uint32_t>(placement), static_cast<std::uint32_t>(model));
        if (output.size() > limit) throw std::runtime_error("");
        std::ofstream stream(argv[6], std::ios::binary);
        stream.exceptions(std::ios::failbit | std::ios::badbit);
        stream.write(output.data(), output.size());
        stream.close();
        return 0;
    }
    if (operation == "gadget-options") {
        if (argc != 5)
            throw std::runtime_error("");
        constexpr std::size_t limit = 128 * 1024 * 1024;
        const archive_scenery::Schema schema(read_file(argv[2], limit));
        const auto placement = positive_integer(argv[3]);
        if (placement > UINT32_MAX) throw std::runtime_error("");
        std::cout << archive_scenery::gadget_options(read_file(argv[4], limit), schema,
            static_cast<std::uint32_t>(placement)).dump() << '\n';
        return 0;
    }
    if (operation == "preparation") {
        if (argc != 4) throw std::runtime_error("");
        constexpr std::size_t limit = 128 * 1024 * 1024;
        const archive_scenery::Schema schema(read_file(argv[2], limit));
        std::cout << archive_scenery::preparation(read_file(argv[3], limit), schema).dump() << '\n';
        return 0;
    }
    if (operation == "clone-gadget-options") {
        if (argc != 8)
            throw std::runtime_error("");
        constexpr std::size_t limit = 128 * 1024 * 1024;
        const archive_scenery::Schema schema(read_file(argv[2], limit));
        const auto donor = positive_integer(argv[3]);
        if (donor > UINT32_MAX || std::filesystem::exists(argv[7]))
            throw std::runtime_error("");
        const auto input = read_file(argv[6], limit);
        const auto original = archive_scenery::gadget_options(input, schema, static_cast<std::uint32_t>(donor));
        const auto ids = archive_scenery::allocate_option_console(input, schema, static_cast<std::uint32_t>(donor));
        auto furniture = nlohmann::json::parse(read_file(argv[5], limit));
        furniture["placement"] = ids.at("placement");
        const auto labels = nlohmann::json::parse(read_file(argv[4], limit)).get<std::vector<std::string>>();
        const auto revised = archive_scenery::revise_gadget_options(input, schema, input,
            ids.at("prefab").get<std::uint32_t>(), labels, &furniture, original.at("prefab").get<std::uint32_t>());
        if (revised.size() > limit) throw std::runtime_error("");
        std::ofstream stream(argv[7], std::ios::binary);
        stream.exceptions(std::ios::failbit | std::ios::badbit);
        stream.write(revised.data(), revised.size());
        stream.close();
        std::cout << ids.dump() << '\n';
        return 0;
    }
    if (operation == "revise-gadget-options") {
        if (argc != 8 && argc != 9)
            throw std::runtime_error("");
        const auto* output = argv[argc - 1];
        if (std::filesystem::exists(output)) throw std::runtime_error("");
        constexpr std::size_t limit = 128 * 1024 * 1024;
        const archive_scenery::Schema schema(read_file(argv[2], limit));
        const auto prefab = positive_integer(argv[4]);
        if (prefab > UINT32_MAX) throw std::runtime_error("");
        const auto labels = nlohmann::json::parse(read_file(argv[5], limit)).get<std::vector<std::string>>();
        const auto furniture = argc == 9 ? nlohmann::json::parse(read_file(argv[6], limit)) : nlohmann::json{};
        const auto revised = archive_scenery::revise_gadget_options(read_file(argv[argc - 2], limit), schema,
            read_file(argv[3], limit), static_cast<std::uint32_t>(prefab), labels, furniture.is_null() ? nullptr : &furniture);
        if (revised.size() > limit) throw std::runtime_error("");
        std::ofstream stream(output, std::ios::binary);
        stream.exceptions(std::ios::failbit | std::ios::badbit);
        stream.write(revised.data(), revised.size());
        stream.close();
        return 0;
    }
    if (operation == "revise-scenery" || operation == "revise-script" || operation == "resize-studio") {
        const bool script = operation == "revise-script";
        if (argc != (script ? 8 : 7))
            throw std::runtime_error("");
        const auto* output_path = argv[argc - 1];
        if (std::filesystem::exists(output_path)) throw std::runtime_error("");
        constexpr std::size_t limit = 128 * 1024 * 1024;
        const archive_scenery::Schema schema(read_file(argv[2], limit));
        const auto input = read_file(argv[argc - 2], limit);
        const auto output = [&] {
            if (script)
                return archive_scenery::revise_script(input, schema, argv[3], read_file(argv[4], limit),
                                                     read_file(argv[5], limit));
            const auto baseline = nlohmann::json::parse(read_file(argv[3], limit));
            const auto replacement = nlohmann::json::parse(read_file(argv[4], limit));
            if(operation=="resize-studio")return archive_scenery::resize_studio(input,schema,baseline,replacement);
            if (!baseline.is_array() || !replacement.is_array() || baseline.empty() || replacement.empty())
                throw std::runtime_error("");
            return archive_scenery::revise(input, schema, baseline, replacement);
        }();
        if (output.size() > limit) throw std::runtime_error("");
        std::ofstream stream(output_path, std::ios::binary);
        stream.exceptions(std::ios::failbit | std::ios::badbit);
        stream.write(output.data(), output.size());
        stream.close();
        return 0;
    }
    const bool publishing = operation == "publish";
    if (argc != (publishing ? 9 : 6))
        throw std::runtime_error("");
    if (operation != "pack" && operation != "unpack" && !publishing)
        throw std::runtime_error("");
    const std::string_view signature = argv[2];
    if (signature.size() != 4) throw std::runtime_error("");
    const auto output_limit = positive_integer(argv[3]);
    if (output_limit > LZ4_MAX_INPUT_SIZE)
        throw std::runtime_error("");
    if (std::filesystem::exists(argv[5])) throw std::runtime_error("");

    const bool packing = operation != "unpack";
    const auto input_limit = packing ? output_limit
        : signature.size() + checked(LZ4F_compressFrameBound(output_limit, nullptr));
    auto input = read_file(argv[4], input_limit);
    if (publishing) {
        input = stamp_archive(input, argv[6], positive_integer(argv[7]), positive_integer(argv[8]));
        if (input.size() > output_limit)
            throw std::runtime_error("");
    }
    const auto output = packing ? compress_frame(input, signature)
                                : decompress_frame(input, signature, output_limit);
    const auto metadata = publishing ? nlohmann::json{
        {"archive_md5", digest(input, EVP_md5())},
        {"sha256", digest(output, EVP_sha256())},
    } : nlohmann::json{};
    std::ofstream stream(argv[5], std::ios::binary | std::ios::trunc);
    stream.exceptions(std::ios::failbit | std::ios::badbit);
    stream.write(output.data(), output.size());
    stream.close();
    if (publishing) std::cout << metadata.dump() << '\n';
    return 0;
} catch (const std::exception& error) {
    return 1;
}

#else
#include <array>
#include <algorithm>
#include <bit>
#include <cmath>
#include <filesystem>
#include <unordered_map>
#include <unordered_set>
#include <nlohmann/json.hpp>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <iterator>
#include <optional>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

using Bytes = std::string;
using View = std::string_view;
struct Field {
    unsigned number;
    unsigned wire;
    std::uint64_t value;
    View bytes;
    View encoded;
};

std::uint32_t read_be(View data, std::size_t pos) {
    std::uint32_t word = 0;
    for (unsigned i = 0; i < 4; ++i)
        word = (word << 8) | static_cast<unsigned char>(data.at(pos + i));
    return word;
}

std::uint64_t varint(View data, std::size_t& pos) {
    std::uint64_t value = 0;
    for (unsigned shift = 0; shift < 64; shift += 7) {
        const auto byte = static_cast<unsigned char>(data.at(pos++));
        if (shift == 63 && byte > 1) throw std::runtime_error("");
        value |= std::uint64_t(byte & 0x7f) << shift;
        if (!(byte & 0x80)) return value;
    }
    throw std::runtime_error("");
}

std::vector<Field> parse(View data) {
    std::vector<Field> entries;
    std::size_t pos = 0;
    while (pos < data.size()) {
        const auto start = pos;
        const auto key = varint(data, pos);
        Field field{unsigned(key >> 3), unsigned(key & 7), 0, {}, {}};
        if (field.number == 0 || key >> 32) throw std::runtime_error("");
        std::size_t len = 0;
        switch (field.wire) {
            case 0: field.value = varint(data, pos); break;
            case 1: len = 8; break;
            case 2: len = varint(data, pos); break;
            case 5: len = 4; break;
            default: throw std::runtime_error("");
        }
        if (len > data.size() - pos) throw std::runtime_error("");
        field.bytes = data.substr(pos, len);
        pos += len;
        field.encoded = data.substr(start, pos - start);
        entries.push_back(field);
    }
    return entries;
}

Bytes read_file(const char* path) {
    std::ifstream stream(path, std::ios::binary);
    if (!stream) throw std::runtime_error("");
    return {std::istreambuf_iterator<char>(stream), std::istreambuf_iterator<char>()};
}

View payload(View data) {
    if (data.size() < 24 || read_be(data, 0) != data.size() - 4 ||
        read_be(data, 16) != data.size() - 24 ||
        read_be(data, data.size() - 4) != 0x679)
        throw std::runtime_error("");
    return data.substr(20, data.size() - 24);
}

void append_varint(Bytes& result, std::uint64_t value) {
    while (value >= 0x80) {
        result += static_cast<char>((value & 0x7f) | 0x80);
        value >>= 7;
    }
    result += static_cast<char>(value);
}

void append_string(Bytes& result, unsigned tag, View text) {
    append_varint(result, (tag << 3) | 2);
    append_varint(result, text.size());
    result += text;
}

void append_be(Bytes& result, std::uint32_t value) {
    for (int shift = 24; shift >= 0; shift -= 8)
        result += static_cast<char>(value >> shift);
}

void write_save(const char* path, View file, View new_payload) {
    if (new_payload.size() > UINT32_MAX - 20) throw std::runtime_error("");
    Bytes result;
    append_be(result, new_payload.size() + 20);
    result += file.substr(4, 12);
    append_be(result, new_payload.size());
    result += new_payload;
    result += file.substr(file.size() - 4);
    if (payload(result) != new_payload) throw std::runtime_error("");
    std::ofstream stream(path, std::ios::binary);
    stream.exceptions(std::ios::failbit | std::ios::badbit);
    stream.write(result.data(), result.size());
    stream.close();
}

Bytes number(unsigned tag, std::uint64_t value) {
    Bytes result;
    append_varint(result, tag << 3);
    append_varint(result, value);
    return result;
}

Bytes message(unsigned tag, View body) {
    Bytes result;
    append_string(result, tag, body);
    return result;
}

const Field* find_field(const std::vector<Field>& fields, unsigned tag, unsigned wire) {
    const Field* found = nullptr;
    for (const auto& field : fields) {
        if (field.number != tag || field.wire != wire) continue;
        if (found) throw std::runtime_error("");
        found = &field;
    }
    return found;
}

Field require(View body, unsigned tag, unsigned wire) {
    const auto fields = parse(body);
    const auto* found = find_field(fields, tag, wire);
    if (!found) throw std::runtime_error("");
    return *found;
}

Bytes with_field(View body, unsigned tag, unsigned wire, View encoded) {
    Bytes result;
    const auto fields = parse(body);
    const auto* found = find_field(fields, tag, wire);
    for (const auto& field : fields) result += &field == found ? encoded : field.encoded;
    if (!found) result += encoded;
    return result;
}

using Position = std::array<float, 3>;
using Json = nlohmann::json;
constexpr View ArenaPrefix = "DPS Arena / ";
constexpr unsigned ClassicModeField = 42;
constexpr std::uint64_t SceneObjectStart = 1078000000;
constexpr std::uint64_t SceneObjectEnd = 1082130432;

Bytes vector3(const Position& point) {
    Bytes result;
    for (unsigned axis = 0; axis < point.size(); ++axis) {
        if (!std::isfinite(point[axis])) throw std::runtime_error("");
        if (point[axis] == 0) continue;
        append_varint(result, ((axis + 1) << 3) | 5);
        const auto bits = std::bit_cast<std::uint32_t>(point[axis]);
        for (unsigned shift = 0; shift < 32; shift += 8)
            result += static_cast<char>(bits >> shift);
    }
    return result;
}

float read_float(View bytes) {
    std::uint32_t bits = 0;
    for (unsigned i = 0; i < 4; ++i)
        bits |= std::uint32_t(static_cast<unsigned char>(bytes.at(i))) << (8 * i);
    return std::bit_cast<float>(bits);
}

Bytes float_field(unsigned tag, float value) {
    Bytes encoded;
    append_varint(encoded, (tag << 3) | 5);
    const auto bits = std::bit_cast<std::uint32_t>(value);
    for (unsigned shift = 0; shift < 32; shift += 8)
        encoded += static_cast<char>(bits >> shift);
    return encoded;
}

Bytes set_terrain_from_reference_cell(View root, View reference_root, const Json& layout) {
    const auto reference = layout.at("terrainMaterialReference").get<std::array<float, 2>>();
    const auto terrain = require(require(root, 7, 2).bytes, 1, 2);
    const auto reference_terrain = require(require(reference_root, 7, 2).bytes, 1, 2);
    const auto origin_fields = parse(require(require(reference_terrain.bytes, 3, 2).bytes, 1, 2).bytes);
    const auto axis = [&](unsigned tag) {
        const auto field = find_field(origin_fields, tag, 5);
        return field ? read_float(field->bytes) : 0.0f;
    };
    constexpr float cell_metres = 5.0f;
    const auto x = std::lround((reference[0] - axis(1)) / cell_metres);
    const auto z = std::lround((reference[1] - axis(3)) / cell_metres);
    if (x < 0 || x > 65535 || z < 0 || z > 65535)
        throw std::runtime_error("");
    const auto key = (std::uint64_t(z) << 16) | std::uint64_t(x);
    const auto reference_cells = parse(reference_terrain.bytes);
    const auto sample = std::ranges::find_if(reference_cells, [&](const Field& entry) {
        return entry.number == 4 && entry.wire == 2 && require(entry.bytes, 1, 0).value == key;
    });
    if (sample == reference_cells.end())
        throw std::runtime_error("");
    const auto material = require(sample->bytes, 3, 0);
    Bytes cells;
    for (const auto& entry : parse(terrain.bytes)) {
        if (entry.number == 4 && entry.wire == 2)
            cells += message(4, with_field(entry.bytes, 3, 0, material.encoded));
        else
            cells += entry.encoded;
    }
    const auto terrains = require(root, 7, 2).bytes;
    return with_field(root, 7, 2, message(7, with_field(terrains, 1, 2, message(1, cells))));
}

struct SkyKey {
    unsigned minute;
    double value;
};

Bytes freeze_sky_curve(View curve, unsigned minute) {
    using namespace std;
    vector<SkyKey> keys;
    optional<unsigned> value_wire;
    Bytes key_fields;
    for (const auto& entry : parse(curve)) {
        if (entry.number == 2 && (entry.wire == 0 || entry.wire == 5))
            value_wire = entry.wire;
        if (entry.number != 3 || entry.wire != 2) continue;
        key_fields += entry.encoded;
        const auto at = parse(require(entry.bytes, 2, 2).bytes);
        const auto hour = find_field(at, 1, 0);
        const auto minutes = find_field(at, 2, 0);
        const auto at_minute = (hour ? hour->value * 60 : 0) + (minutes ? minutes->value : 0);
        if (at_minute >= 1440) throw runtime_error("");
        double value = 0;
        for (const auto& key : parse(entry.bytes)) {
            if (key.number != 1) continue;
            if ((key.wire != 0 && key.wire != 5) || (value_wire && *value_wire != key.wire))
                throw runtime_error("");
            value_wire = key.wire;
            value = key.wire == 5 ? double(read_float(key.bytes)) : double(key.value);
        }
        keys.push_back({unsigned(at_minute), value});
    }
    if (keys.empty()) {
        for (const auto& field : parse(curve))
            if (field.number == 2) return Bytes(field.encoded);
        return {};
    }
    ranges::sort(keys, {}, &SkyKey::minute);
    const auto next = ranges::upper_bound(keys, minute, {}, &SkyKey::minute);
    const auto& from = next == keys.begin() ? keys.back() : *prev(next);
    const auto& to = next == keys.end() ? keys.front() : *next;
    const auto begin = int(from.minute) - (next == keys.begin() ? 1440 : 0);
    const auto end = int(to.minute) + (next == keys.end() ? 1440 : 0);
    const float fraction = float(int(minute) - begin) / float(end - begin);
    if (value_wire == 0) {
        uint32_t color = 0;
        for (unsigned shift = 0; shift < 32; shift += 8) {
            const auto first = (uint32_t(from.value) >> shift) & 255;
            const auto last = (uint32_t(to.value) >> shift) & 255;
            color |= uint32_t(lerp(float(first), float(last), fraction)) << shift;
        }
        return (color ? number(2, color) : Bytes{}) + key_fields;
    }
    const auto smooth = fraction * fraction * (3 - 2 * fraction);
    const auto value = lerp(float(from.value), float(to.value), smooth);
    return (value ? float_field(2, value) : Bytes{}) + key_fields;
}

Bytes set_starting_sky(View root, const Json& setting) {
    const auto hour = setting.at("hour").get<unsigned>();
    if (hour > 23 || setting.at("stars") != false || setting.at("clouds") != false ||
        setting.at("milkyWay") != false)
        throw std::runtime_error("");

    Bytes environments;
    unsigned changed = 0;
    for (const auto& entry : parse(require(root, 15, 2).bytes)) {
        if (entry.number != 1 || entry.wire != 2 || require(entry.bytes, 2, 0).value != 26) {
            environments += entry.encoded;
            continue;
        }
        Bytes environment;
        for (const auto& part : parse(entry.bytes)) {
            if (part.number != 4 || part.wire != 2 || require(part.bytes, 1, 0).value != 70) {
                environment += part.encoded;
                continue;
            }
            const auto wrapper = require(part.bytes, 75, 2).bytes;
            const auto body = require(wrapper, 1, 2).bytes;
            const auto settings = require(body, 1, 2).bytes;
            const auto fields = parse(settings);
            Bytes night;
            unsigned curves = 0;
            for (const auto& field : fields) {
                if (field.number >= 24 && field.number <= 57 && field.wire == 2) {
                    night += message(field.number, freeze_sky_curve(field.bytes, hour * 60));
                    ++curves;
                } else if (field.number != 3 && field.number != 6 && field.number != 58 &&
                           (field.number < 13 || field.number > 20)) {
                    night += field.encoded;
                }
            }
            if (!curves) throw std::runtime_error("");
            if (hour) night += number(58, hour);
            const auto edited = with_field(body, 1, 2, message(1, night));
            const auto wrapped = with_field(wrapper, 1, 2, message(1, edited));
            environment += message(4, with_field(part.bytes, 75, 2, message(75, wrapped)));
            ++changed;
        }
        environments += message(1, environment);
    }
    if (changed != 1) throw std::runtime_error("");
    return with_field(root, 15, 2, message(15, environments));
}

Bytes scenery(std::uint64_t id, std::uint64_t asset, View name, const Position& position,
              const Position& scale, float yaw, bool solid, std::optional<unsigned> color) {
    const auto model = number(1, asset) + number(2, 1);
    const auto label = number(1, 1) + message(11, message(1, name) + number(2, 1));
    const auto transform = message(1, vector3(position)) + message(2, vector3({0, yaw, 0})) +
                           message(3, vector3(scale)) + number(501, UINT32_MAX);
    const auto collision = solid ? number(1, 1) + number(2, 1) : Bytes{};
    Bytes material;
    if (color) {
        if (*color > 0xffffff) throw std::runtime_error("");
        constexpr unsigned cover_model_color = 6700;
        material = message(6, number(1, 22) + message(32, number(1, 1) +
            number(3, 0xff000000 | *color) + float_field(4, 100.0f) + number(5, *color) +
            number(6, cover_model_color)));
    }
    return number(1, id) + message(2, model) + message(5, label) +
           message(6, number(1, 1) + message(11, transform)) +
           message(6, number(1, 5) + message(15, collision)) + material + number(8, asset);
}

bool is_arena_prop(View entity) {
    for (const auto& field : parse(entity)) {
        if (field.number != 5 || field.wire != 2 || require(field.bytes, 1, 0).value != 1) continue;
        return require(require(field.bytes, 11, 2).bytes, 1, 2).bytes.starts_with(ArenaPrefix);
    }
    return false;
}

Bytes add_arena(View root, const Json& layout, const Json& catalog) {
    std::unordered_map<std::string, std::vector<std::uint64_t>> assets;
    for (const auto& asset : catalog.at("assets"))
        if (asset.contains("icon") && asset.at("icon").is_string())
            assets[asset.at("icon").get<std::string>()].push_back(asset.at("id").get<std::uint64_t>());

    Bytes entities;
    std::unordered_set<std::uint64_t> existing, replaced;
    for (const auto& field : parse(require(root, 5, 2).bytes)) {
        if (field.number == 1 && field.wire == 2) {
            const auto id = require(field.bytes, 1, 0).value;
            if (!existing.insert(id).second) throw std::runtime_error("");
            if (is_arena_prop(field.bytes)) {
                replaced.insert(id);
                continue;
            }
        }
        entities += field.encoded;
    }
    for (auto id : replaced) existing.erase(id);

    auto props = layout.at("arena");
    if (const auto studio = layout.find("studio"); studio != layout.end()) {
        const auto asset = studio->at("asset").get<std::string>();
        const auto tile = studio->value("tileAsset", asset);
        Position tile_size{1, 1, 1};
        if (tile != asset) {
            const auto& catalog_assets = catalog.at("assets");
            const auto found = std::ranges::find_if(catalog_assets, [&](const Json& entry) {
                return entry.value("icon", std::string{}) == tile;
            });
            if (found == catalog_assets.end() || assets.at(tile).size() != 1)
                throw std::runtime_error("");
            tile_size = found->at("size").get<Position>();
            if (!std::ranges::all_of(tile_size, [](float n) { return std::isfinite(n) && n > 0; }))
                throw std::runtime_error("");
        }
        studio::generate(*studio, tile_size, [&](const std::string& name, studio::Cell cell, const char* color, bool solid) {
            props.push_back({{"name", name}, {"asset", solid ? asset : tile}, {"position", cell.position},
                             {"scale", cell.scale}, {"rgb", studio->at(color)}, {"solid", solid}});
        });
    }
    if (const auto deck = layout.find("deck"); deck != layout.end()) {
        const auto icon = deck->at("asset").get<std::string>();
        const auto& catalog_assets = catalog.at("assets");
        const auto asset = std::ranges::find_if(catalog_assets, [&](const Json& entry) {
            return entry.value("icon", std::string{}) == icon;
        });
        if (asset == catalog_assets.end() || assets.at(icon).size() != 1)
            throw std::runtime_error("");
        const auto size = asset->at("size").get<Position>();
        if (!std::ranges::all_of(size, [](float extent) { return std::isfinite(extent) && extent > 0; }))
            throw std::runtime_error("");
        const auto dimensions = deck->at("tiles").get<std::array<unsigned, 2>>();
        if (!dimensions[0] || !dimensions[1] || dimensions[0] > 20 || dimensions[1] > 20)
            throw std::runtime_error("");
        const auto center = deck->at("center").get<Position>();
        for (unsigned row = 0; row < dimensions[1]; ++row) {
            for (unsigned col = 0; col < dimensions[0]; ++col) {
                const auto x = center[0] + (col - (dimensions[0] - 1) / 2.0f) * size[0];
                const auto z = center[2] + (row - (dimensions[1] - 1) / 2.0f) * size[2];
                props.push_back({{"name", "Deck " + std::to_string(row + 1) + "/" + std::to_string(col + 1)},
                                 {"asset", icon}, {"position", {x, center[1] - size[1], z}}, {"solid", false}});
            }
        }
    }
    std::uint64_t next = SceneObjectStart;
    Bytes rows;
    std::unordered_set<std::string> names;
    for (const auto& prop : props) {
        const auto name = std::string(ArenaPrefix) + prop.at("name").get<std::string>();
        if (!names.insert(name).second) throw std::runtime_error("");
        const auto key = prop.at("asset").get<std::string>();
        const auto asset = assets.find(key);
        if (asset == assets.end() || asset->second.size() != 1)
            throw std::runtime_error("");
        while (existing.contains(next)) ++next;
        if (next >= SceneObjectEnd) throw std::runtime_error("");
        const auto scale = prop.value("scale", Position{1, 1, 1});
        if (!std::ranges::all_of(scale, [](float n) { return std::isfinite(n) && n > 0; }))
            throw std::runtime_error("");
        const auto color = prop.contains("rgb") ? std::optional{prop.at("rgb").get<unsigned>()} : std::nullopt;
        entities += message(1, scenery(next, asset->second.front(), name,
            prop.at("position").get<Position>(), scale, prop.value("yaw", 0.0f), prop.at("solid").get<bool>(), color));
        rows += message(5, number(1, 200) + number(2, next));
        ++next;
    }

    Bytes tabs;
    unsigned matched = 0;
    for (const auto& tab : parse(require(root, 6, 2).bytes)) {
        if (tab.number != 1 || tab.wire != 2 || require(tab.bytes, 1, 0).value != 3) {
            tabs += tab.encoded;
            continue;
        }
        ++matched;
        Bytes list;
        for (const auto& row : parse(require(tab.bytes, 3, 2).bytes)) {
            if (row.number == 5 && row.wire == 2 && require(row.bytes, 1, 0).value == 200 &&
                replaced.contains(require(row.bytes, 2, 0).value)) continue;
            list += row.encoded;
        }
        tabs += message(1, with_field(tab.bytes, 3, 2, message(3, list + rows)));
    }
    if (matched != 1) throw std::runtime_error("");
    const auto with_entities = with_field(root, 5, 2, message(5, entities));
    return with_field(with_entities, 6, 2, message(6, tabs));
}

Bytes update_hud(View root, View hud) {
    if (hud.empty()) throw std::runtime_error("");
    Bytes scripts;
    unsigned matched = 0;
    for (const auto& entry : parse(require(root, 50, 2).bytes)) {
        if (entry.number != 1 || entry.wire != 2 || require(entry.bytes, 2, 2).bytes != "DPS_Hud") {
            scripts += entry.encoded;
            continue;
        }
        ++matched;
        scripts += message(1, with_field(entry.bytes, 5, 2, message(5, hud)));
    }
    if (matched != 1) throw std::runtime_error("");
    return with_field(root, 50, 2, message(50, scripts));
}

bool is_classic(View root) {
    const auto fields = parse(root);
    const auto* mode = find_field(fields, ClassicModeField, 0);
    if (mode && mode->value > 1) throw std::runtime_error("");
    return mode && mode->value == 1;
}

void check_beyond(View root) {
    if (is_classic(root)) throw std::runtime_error("");
}

Bytes bind_local_slot(View root, View slot, View expected_name) {
    const auto local_id = require(slot, 1, 0).value;
    if (!local_id || require(slot, 52, 0).value != local_id)
        throw std::runtime_error("");
    if (expected_name.empty() || require(slot, 2, 2).bytes != expected_name)
        throw std::runtime_error("");

    Bytes result(root);
    for (const auto tag : {1u, 39u, 40u, 41u, 52u, 53u})
        result = with_field(result, tag, 0, require(slot, tag, 0).encoded);
    result = with_field(result, 2, 2, require(slot, 2, 2).encoded);
    check_beyond(result);
    return result;
}

Json publication_spawn(const Json& operations) {
    if (!operations.is_array()) throw std::runtime_error("");
    Json spawn;
    for (const auto& operation : operations) {
        if (operation.at("tool") != "scene_set_spawn") continue;
        if (!spawn.is_null()) throw std::runtime_error("");
        const auto& args = operation.at("args");
        spawn = Json::object();
        for (const auto key : {"position", "rotation"}) {
            const auto& vector = args.at(key);
            if (!vector.is_array() || vector.size() != 3)
                throw std::runtime_error("");
            for (const auto& component : vector) {
                if (!component.is_number() || !std::isfinite(component.get<float>()))
                    throw std::runtime_error("");
            }
            spawn[key] = vector;
        }
    }
    if (spawn.is_null()) throw std::runtime_error("");
    return spawn;
}

std::uint64_t spawn_preset_id(View level) {
    const auto record = require(require(level, 3, 2).bytes, 2, 2).bytes;
    const auto id = require(record, 2, 0).value;
    if (!id) throw std::runtime_error("");
    return id;
}

Bytes set_classic_spawn(View root, const Json& spawn) {
    const auto level = require(root, 11, 2).bytes;
    const auto point_id = spawn_preset_id(level);
    Bytes points;
    unsigned matches = 0;
    for (const auto& item : parse(require(level, 5, 2).bytes)) {
        if (item.number != 1 || item.wire != 2 || require(item.bytes, 1, 0).value != point_id) {
            points += item.encoded;
            continue;
        }
        auto point = with_field(item.bytes, 2, 2, message(2, vector3(spawn.at("position").get<Position>())));
        point = with_field(point, 3, 2, message(3, vector3(spawn.at("rotation").get<Position>())));
        points += message(1, point);
        ++matches;
    }
    if (matches != 1) throw std::runtime_error("");
    return with_field(root, 11, 2, message(11, with_field(level, 5, 2, message(5, points))));
}

Field matching_field(View body, unsigned tag, const auto& predicate, View description) {
    std::optional<Field> matched;
    for (const auto& field : parse(body)) {
        if (field.number != tag || field.wire != 2 || !predicate(field.bytes)) continue;
        if (matched) throw std::runtime_error("");
        matched = field;
    }
    if (!matched) throw std::runtime_error("");
    return *matched;
}

Position read_position(View vector) {
    const auto parts = parse(vector);
    Position position{};
    for (unsigned axis = 0; axis < position.size(); ++axis) {
        if (const auto* part = find_field(parts, axis + 1, 5)) {
            position[axis] = read_float(part->bytes);
            if (!std::isfinite(position[axis])) throw std::runtime_error("");
        }
    }
    return position;
}

Json publication_info(View root) {
    const auto guid = require(root, 1, 0).value;
    const auto owner = require(root, 39, 0).value;
    if (!guid || !owner || require(root, 52, 0).value != guid)
        throw std::runtime_error("");
    const auto name = require(root, 2, 2).bytes;
    if (name.empty()) throw std::runtime_error("");
    const auto level = require(root, 11, 2).bytes;
    const auto id = spawn_preset_id(level);
    const auto point = matching_field(require(level, 5, 2).bytes, 1, [=](View record) {
        return require(record, 1, 0).value == id;
    }, "authored spawn preset");
    return Json{
        {"guid", guid},
        {"owner_uid", owner},
        {"name", name},
        {"select_owned_party", is_classic(root)},
        {"spawn", {
            {"position", read_position(require(point.bytes, 2, 2).bytes)},
            {"rotation", read_position(require(point.bytes, 3, 2).bytes)}
        }}
    };
}

Field record_kind(View body, unsigned tag, unsigned kind);

Json publication_scenery(View root, const Json& layout) {
    const auto studio = layout.value("studio", Json::object());
    const auto surface = studio.find("tileSurface");
    const auto tile_prefix = std::string(ArenaPrefix) + "Tile ";
    Json rows = Json::array();
    for (const auto& field : parse(require(root, 5, 2).bytes)) {
        if (field.number != 1 || field.wire != 2 || !is_arena_prop(field.bytes)) continue;
        const auto data = field.bytes;
        const auto label = require(record_kind(data, 5, 1).bytes, 11, 2).bytes;
        if (require(label, 2, 0).value != 1)
            throw std::runtime_error("");
        const auto transform = require(record_kind(data, 6, 1).bytes, 11, 2).bytes;
        const auto collision = require(record_kind(data, 6, 5).bytes, 15, 2).bytes;
        Json entry{
            {"id", require(data, 1, 0).value},
            {"asset", require(data, 8, 0).value},
            {"position", read_position(require(transform, 1, 2).bytes)},
            {"rotation", read_position(require(transform, 2, 2).bytes)},
            {"scale", read_position(require(transform, 3, 2).bytes)},
            {"solid", !collision.empty()},
        };
        for (const auto& component : parse(data)) {
            if (component.number != 6 || component.wire != 2 ||
                require(component.bytes, 1, 0).value != 22) continue;
            const auto color = require(component.bytes, 32, 2).bytes;
            entry["argb"] = require(color, 3, 0).value;
            entry["opacity"] = read_float(require(color, 4, 5).bytes);
            const auto fields = parse(color);
            const auto* rgb = find_field(fields, 5, 0);
            entry["rgb"] = rgb ? rgb->value : 0;
        }
        if (surface != studio.end() && require(label, 1, 2).bytes.starts_with(tile_prefix))
            entry["surface"] = *surface;
        rows.push_back(std::move(entry));
    }
    if (rows.empty()) throw std::runtime_error("");
    return rows;
}

Field record_kind(View body, unsigned tag, unsigned kind) {
    return matching_field(body, tag, [=](View record) {
        return require(record, 1, 0).value == kind;
    }, "record kind " + std::to_string(kind));
}

void append_section(Bytes& root, unsigned tag, View additions) {
    root = with_field(root, tag, 2, message(tag, Bytes(require(root, tag, 2).bytes) + Bytes(additions)));
}

void add_library_row(Bytes& root, unsigned tab_kind, unsigned row_kind, std::uint64_t id) {
    const auto library = require(root, 6, 2).bytes;
    const auto tab = record_kind(library, 1, tab_kind);
    const auto list = require(tab.bytes, 3, 2).bytes;
    const auto row = message(5, number(1, row_kind) + number(2, id));
    const auto changed_tab = message(1, with_field(tab.bytes, 3, 2, message(3, Bytes(list) + row)));
    const auto offset = static_cast<std::size_t>(tab.encoded.data() - library.data());
    Bytes changed_library(library);
    changed_library.replace(offset, tab.encoded.size(), changed_tab);
    root = with_field(root, 6, 2, message(6, changed_library));
}

void add_classic_target(Bytes& root, View design, const Json& target) {
    const auto name = target.at("prefab").get<std::string>();
    const auto prefab = matching_field(require(design, 4, 2).bytes, 1, [&](View record) {
        return require(require(record_kind(record, 6, 1).bytes, 11, 2).bytes, 1, 2).bytes == name;
    }, name);
    const auto prefab_id = require(prefab.bytes, 1, 0).value;
    const auto asset = require(prefab.bytes, 2, 0).value;
    const auto templates = require(root, 4, 2).bytes;
    for (const auto& record : parse(templates))
        if (record.number == 1 && record.wire == 2 && require(record.bytes, 1, 0).value == prefab_id)
            throw std::runtime_error("");

    const auto graph_name = target.at("graph").get<std::string>();
    const auto graph = matching_field(require(design, 10, 2).bytes, 1, [&](View group) {
        return require(require(group, 1, 2).bytes, 2, 2).bytes == graph_name;
    }, graph_name);
    const auto graph_id = require(require(require(graph.bytes, 1, 2).bytes, 1, 2).bytes, 5, 0).value;
    const auto mount = require(record_kind(prefab.bytes, 7, 3).bytes, 13, 2).bytes;
    if (require(require(require(mount, 1, 2).bytes, 1, 2).bytes, 2, 0).value != graph_id)
        throw std::runtime_error("");
    const auto graph_section = Bytes(require(root, 10, 2).bytes);
    for (const auto& group : parse(graph_section)) {
        if (group.number != 1 || group.wire != 2) continue;
        for (const auto& entry : parse(group.bytes)) {
            if (entry.number == 1 && entry.wire == 2 &&
                require(require(entry.bytes, 1, 2).bytes, 5, 0).value == graph_id)
                throw std::runtime_error("");
        }
    }

    const auto entities = require(root, 5, 2).bytes;
    std::unordered_set<std::uint64_t> ids;
    for (const auto& entry : parse(entities))
        if (entry.number == 1 && entry.wire == 2) ids.insert(require(entry.bytes, 1, 0).value);
    auto id = SceneObjectStart;
    while (ids.contains(id)) ++id;
    if (id >= SceneObjectEnd) throw std::runtime_error("");
    Bytes placed = number(1, id) + message(2, number(1, prefab_id));
    unsigned transforms = 0;
    for (const auto& part : parse(prefab.bytes)) {
        if (part.wire != 2 || part.number < 6 || part.number > 8) continue;
        View data = part.bytes;
        Bytes edited;
        if (part.number == 7 && require(data, 1, 0).value == 1) {
            auto transform = Bytes(require(data, 11, 2).bytes);
            transform = with_field(transform, 1, 2, message(1, vector3(target.at("position").get<Position>())));
            transform = with_field(transform, 2, 2, message(2, vector3(target.at("rotation").get<Position>())));
            edited = with_field(data, 11, 2, message(11, transform));
            data = edited;
            ++transforms;
        }
        placed += message(part.number - 1, data);
    }
    if (transforms != 1 || require(require(record_kind(placed, 6, 4).bytes, 14, 2).bytes, 1, 0).value != 1)
        throw std::runtime_error("");
    placed += number(8, asset);
    append_section(root, 4, prefab.encoded);
    append_section(root, 5, message(1, placed));
    root = with_field(root, 10, 2, message(10, Bytes(graph.encoded) + Bytes(graph_section)));
    add_library_row(root, 6, 100, prefab_id);
    add_library_row(root, 3, 200, id);
    add_library_row(root, 4, 800, graph_id);
}

void add_classic_measurement_variables(Bytes& root, View design) {
    const auto stage_records = require(design, 5, 2).bytes;
    const auto stage = matching_field(stage_records, 1, [](View entity) {
        return std::ranges::any_of(parse(entity), [](const Field& record) {
            return record.number == 7 && record.wire == 2 && record.bytes.find("DPS_elapsed") != View::npos;
        });
    }, "stage variables");
    const auto variables = record_kind(stage.bytes, 7, 1);
    const auto model = require(stage.bytes, 8, 0).value;
    const auto entities = require(root, 5, 2).bytes;
    const auto native_stage = matching_field(entities, 1, [=](View entity) {
        return require(entity, 8, 0).value == model;
    }, "Classic stage entity");
    const auto variable_record = record_kind(native_stage.bytes, 7, 1);
    if (!require(variable_record.bytes, 11, 2).bytes.empty())
        throw std::runtime_error("");
    const auto offset = static_cast<std::size_t>(variable_record.encoded.data() - native_stage.bytes.data());
    Bytes replacement(native_stage.bytes);
    replacement.replace(offset, variable_record.encoded.size(), variables.encoded);
    Bytes updated_entities(entities);
    updated_entities.replace(native_stage.encoded.data() - entities.data(), native_stage.encoded.size(),
                             message(1, replacement));
    root = with_field(root, 5, 2, message(5, updated_entities));
}

std::optional<Field> ui_block(View record, unsigned tag, unsigned type) {
    for (const auto& field : parse(record)) {
        if (field.number == tag && field.wire == 2 && require(field.bytes, 502, 0).value == type)
            return field;
    }
    return std::nullopt;
}

Bytes rewrite_ui_record(View record, const std::unordered_map<std::uint64_t, std::uint64_t>& ids) {
    const auto id = ids.at(require(record, 501, 0).value);
    Bytes result;
    for (const auto& field : parse(record)) {
        if (field.number == 501 && field.wire == 0) {
            result += number(501, id);
        } else if (field.number == 503 && field.wire == 2) {
            Bytes children;
            std::size_t position = 0;
            while (position < field.bytes.size()) append_varint(children, ids.at(varint(field.bytes, position)));
            result += message(503, children);
        } else if (field.number == 504 && field.wire == 0) {
            result += number(504, ids.at(field.value));
        } else if (field.number == 502 && field.wire == 2 && require(field.bytes, 502, 0).value == 5) {
            const auto identity = require(field.bytes, 11, 2).bytes;
            result += message(502, with_field(field.bytes, 11, 2,
                message(11, with_field(identity, 501, 0, number(501, id)))));
        } else if (field.number == 505 && field.wire == 2) {
            const auto block = parse(field.bytes);
            const auto* inner = find_field(block, 503, 2);
            if (!inner) {
                result += field.encoded;
                continue;
            }
            const auto owner = require(inner->bytes, 504, 2).bytes;
            auto updated = with_field(inner->bytes, 504, 2,
                message(504, with_field(owner, 4, 0, number(4, id))));
            if (require(field.bytes, 502, 0).value == 82) {
                const auto payload = require(updated, 73, 2).bytes;
                const auto root_id = ids.at(require(payload, 501, 0).value);
                updated = with_field(updated, 73, 2,
                    message(73, with_field(payload, 501, 0, number(501, root_id))));
            }
            result += message(505, with_field(field.bytes, 503, 2, message(503, updated)));
        } else {
            result += field.encoded;
        }
    }
    return message(502, result);
}

void add_classic_hud(Bytes& root, View design, View script) {
    const auto design_ui = require(design, 9, 2).bytes;
    const auto box = matching_field(design_ui, 502, [](View record) {
        const auto name = ui_block(record, 505, 15);
        return name && require(require(name->bytes, 12, 2).bytes, 501, 2).bytes == "DPS readout";
    }, "HUD container");
    const auto box_data = ui_block(box.bytes, 505, 82);
    if (!box_data) throw std::runtime_error("");
    const auto box_id = require(box.bytes, 501, 0).value;
    const auto root_id = require(require(require(box_data->bytes, 503, 2).bytes, 73, 2).bytes, 501, 0).value;
    const auto ui = require(root, 9, 2).bytes;
    std::uint64_t last_id = 0;
    for (const auto& record : parse(ui))
        if (record.number == 502 && record.wire == 2)
            last_id = std::max(last_id, require(record.bytes, 501, 0).value);
    std::unordered_map<std::uint64_t, std::uint64_t> ids{{box_id, ++last_id}};

    std::vector<Field> controls;
    std::vector<std::uint64_t> pending{root_id};
    while (!pending.empty()) {
        const auto id = pending.back();
        pending.pop_back();
        if (!ids.emplace(id, ++last_id).second) throw std::runtime_error("");
        const auto control = matching_field(design_ui, 502, [=](View record) {
            return require(record, 501, 0).value == id;
        }, "HUD control");
        controls.push_back(control);
        const auto fields = parse(control.bytes);
        if (const auto children = find_field(fields, 503, 2)) {
            std::size_t position = 0;
            while (position < children->bytes.size()) pending.push_back(varint(children->bytes, position));
        }
    }

    const auto layout = matching_field(ui, 502, [](View record) {
        return ui_block(record, 502, 7).has_value();
    }, "Classic default HUD layout");
    const auto layout_id = require(layout.bytes, 501, 0).value;
    if (!ids.emplace(require(box.bytes, 504, 0).value, layout_id).second)
        throw std::runtime_error("");
    auto children = Bytes(require(layout.bytes, 503, 2).bytes);
    append_varint(children, ids.at(box_id));
    auto roots = Bytes(require(ui, 501, 2).bytes);
    append_varint(roots, ids.at(root_id));
    Bytes updated;
    for (const auto& record : parse(ui)) {
        if (record.number == 501 && record.wire == 2) updated += message(501, roots);
        else if (record.encoded.data() == layout.encoded.data())
            updated += message(502, with_field(layout.bytes, 503, 2, message(503, children)));
        else updated += record.encoded;
    }
    updated += rewrite_ui_record(box.bytes, ids);
    for (const auto& control : controls) updated += rewrite_ui_record(control.bytes, ids);
    root = with_field(root, 9, 2, message(9, updated));

    const auto hud_script = matching_field(require(design, 50, 2).bytes, 1, [](View record) {
        return require(record, 2, 2).bytes == "DPS_Hud";
    }, "HUD script");
    const auto native_scripts = require(root, 50, 2).bytes;
    if (std::ranges::any_of(parse(native_scripts), [](const Field& record) { return record.number == 1; }))
        throw std::runtime_error("");
    root = with_field(root, 50, 2, message(50, Bytes(hud_script.encoded) + Bytes(native_scripts)));
    root = update_hud(root, script);
}

int main(int argc, char** argv) try {
    if (argc == 5 && View(argv[1]) == "publication-furniture") {
        const auto layout = Json::parse(read_file(argv[2]));
        const auto& selected = layout.at("sceneFurniture");
        const auto icon = selected.at("icon").get<std::string>();
        const auto catalog = Json::parse(read_file(argv[3]));
        const auto models = Json::parse(read_file(argv[4]));
        const auto& assets = catalog.at("assets");
        const auto by_icon = [&](const Json& row) { return row.value("icon", std::string{}) == icon; };
        if (icon.empty() || std::ranges::count_if(assets, by_icon) != 1)
            throw std::runtime_error("");
        const auto model = std::ranges::find_if(assets, by_icon)->at("id").get<std::uint32_t>();
        const auto by_id = [&](const Json& row) { return row.value("id", 0u) == model; };
        if (!model || std::ranges::count_if(models, by_id) != 1)
            throw std::runtime_error("");
        const auto gadget = std::ranges::find_if(models, by_id)->at("gadgetId").get<std::uint32_t>();
        if (!gadget) throw std::runtime_error("");
        std::cout << Json{{"gadget", gadget}, {"beyond_model", model},
                          {"position", selected.at("position").get<Position>()},
                          {"rotation", selected.at("rotation").get<Position>()}}.dump() << '\n';
        return 0;
    }
    if (argc == 3 && View(argv[1]) == "publication-info") {
        const auto source = read_file(argv[2]);
        std::cout << publication_info(payload(source)).dump() << '\n';
        return 0;
    }
    if ((argc == 3 || argc == 4) && View(argv[1]) == "publication-scenery") {
        const auto source = read_file(argv[2]);
        const auto layout = argc == 4 ? Json::parse(read_file(argv[3])) : Json::object();
        std::cout << publication_scenery(payload(source), layout).dump() << '\n';
        return 0;
    }
    if (argc == 3 && View(argv[1]) == "publication-spawn") {
        std::cout << publication_spawn(Json::parse(read_file(argv[2]))).dump() << '\n';
        return 0;
    }
    if (argc == 4 && View(argv[1]) == "publication-training") {
        const auto layout = Json::parse(read_file(argv[2]));
        const auto& target = layout.at("trainingTarget");
        const auto model = target.at("model").get<std::string>();
        const auto monsters = Json::parse(read_file(argv[3]));
        if (!monsters.is_array() || model.empty())
            throw std::runtime_error("");
        const auto matching_model = [&](const Json& row) {
            return row.value("monsterName", std::string{}) == model;
        };
        if (std::ranges::count_if(monsters, matching_model) != 1)
            throw std::runtime_error("");
        const auto id = std::ranges::find_if(monsters, matching_model)->at("id").get<std::uint32_t>();
        if (!id) throw std::runtime_error("");
        const auto& arena = layout.at("arena");
        const auto station = [&](std::string_view name) {
            const auto named = [=](const Json& cell) { return cell.at("name") == name; };
            if (std::ranges::count_if(arena, named) != 1)
                throw std::runtime_error("");
            return std::ranges::find_if(arena, named)->at("position").get<Position>();
        };
        std::cout << Json{{"monster", id}, {"level", target.at("level")}, {"position", target.at("position")},
                          {"rotation", target.at("rotation")}, {"party_console", station("Party console")},
                          {"equipment_console", station("Equipment console")}}.dump() << '\n';
        return 0;
    }
    if (argc == 4 && (View(argv[1]) == "publication-furniture" || View(argv[1]) == "publication-decoration")) {
        const auto layout = Json::parse(read_file(argv[2]));
        const auto& placement = layout.at("sceneFurniture");
        const auto decoration = View(argv[1]) == "publication-decoration";
        const auto& selected = decoration ? layout.at("sceneDecoration") : placement;
        const auto icon = selected.at("icon").get<std::string>();
        const auto furniture = Json::parse(read_file(argv[3]));
        if (!furniture.is_array() || icon.empty())
            throw std::runtime_error("");
        std::uint32_t gadget = 0;
        for (const auto& entry : furniture) {
            if (entry.value("icon", std::string{}) != icon) continue;
            const auto models = entry.at("furnitureGadgetID").get<std::vector<std::uint32_t>>();
            if (gadget || std::ranges::count_if(models, [](auto id) { return id != 0; }) != 1)
                throw std::runtime_error("");
            gadget = *std::ranges::find_if(models, [](auto id) { return id != 0; });
        }
        if (!gadget) throw std::runtime_error("");
        const auto position = placement.at("position").get<Position>();
        const auto rotation = placement.at("rotation").get<Position>();
        const auto finite = [](float value) { return std::isfinite(value); };
        if (!std::ranges::all_of(position, finite) || !std::ranges::all_of(rotation, finite))
            throw std::runtime_error("");
        Json result{{"gadget", gadget}, {"position", position}, {"rotation", rotation}};
        if (decoration) {
            const auto scale = selected.at("scale").get<float>();
            if (!std::isfinite(scale) || scale <= 0)
                throw std::runtime_error("");
            const auto prefab = std::string_view(icon);
            if (!prefab.starts_with("UI_") || prefab.size() == 3)
                throw std::runtime_error("");
            result = Json{{"gadget", gadget}, {"scale", scale}, {"prefab_name", prefab.substr(3)}};
        }
        std::cout << result.dump() << '\n';
        return 0;
    }
    if (argc == 9 && View(argv[1]) == "classic") {
        if (std::filesystem::exists(argv[8])) throw std::runtime_error("");
        const auto source = read_file(argv[2]);
        const auto root = payload(source);
        if (!is_classic(root)) throw std::runtime_error("");
        const auto layout = Json::parse(read_file(argv[3]));
        const auto catalog = Json::parse(read_file(argv[4]));
        const auto design = read_file(argv[5]);
        const auto spawn = publication_spawn(Json::parse(read_file(argv[6])));
        auto stage = add_arena(root, layout, catalog);
        stage = set_classic_spawn(stage, spawn);
        if (layout.contains("terrainMaterialReference"))
            stage = set_terrain_from_reference_cell(stage, payload(design), layout);
        if (layout.contains("sky"))
            stage = set_starting_sky(stage, layout.at("sky"));
        add_classic_target(stage, payload(design), layout.at("target"));
        add_classic_measurement_variables(stage, payload(design));
        add_classic_hud(stage, payload(design), read_file(argv[7]));
        write_save(argv[8], source, stage);
        return 0;
    }
    if (argc != 6 && argc != 7)
        throw std::runtime_error("");
    if (std::filesystem::exists(argv[5])) throw std::runtime_error("");
    const auto source = read_file(argv[1]);
    auto root = payload(source);
    check_beyond(root);
    const auto layout = Json::parse(read_file(argv[2]));
    const auto catalog = Json::parse(read_file(argv[3]));
    const auto arena = add_arena(root, layout, catalog);
    auto rebuilt = update_hud(arena, read_file(argv[4]));
    if (layout.contains("terrainMaterialReference"))
        rebuilt = set_terrain_from_reference_cell(rebuilt, root, layout);
    if (layout.contains("sky"))
        rebuilt = set_starting_sky(rebuilt, layout.at("sky"));
    if (argc == 7) {
        const auto slot = read_file(argv[6]);
        if (View(slot).substr(4, 12) != View(source).substr(4, 12))
            throw std::runtime_error("");
        rebuilt = bind_local_slot(rebuilt, payload(slot), layout.at("slotName").get_ref<const std::string&>());
    }
    write_save(argv[5], source, rebuilt);
    return 0;
} catch (const std::exception& error) {
    return 1;
}

#endif
