local U, M = CS.UnityEngine, CS.MoleMole
local function alive(object)
    return object and not object:Equals(nil)
end
local function component(node, name)
    local ok, value = pcall(function() return node:GetComponent(name) end)
    if ok and alive(value) then return value end
    ok, value = pcall(function() return node:GetComponent('MoleMole.'..name) end)
    if ok and alive(value) then return value end
    ok, value = pcall(function() return node:GetComponent(typeof(U.UI[name] or M[name])) end)
    if ok and alive(value) then return value end
    return nil
end

local function visit(root, inspect, include_inactive)
    if not alive(root) then return end
    if not include_inactive and not root.gameObject.activeInHierarchy then return end
    local found = inspect(root)
    if found then return found end
    for index = 0, root.childCount - 1 do
        found = visit(root:GetChild(index), inspect, include_inactive)
        if found then return found end
    end
end

local function native_property(owner, canonical, mapped)
    if not alive(owner) then return nil end
    local ok, value = pcall(function() return owner[canonical] end)
    if ok and alive(value) then return value end
    if mapped ~= '' then
        ok, value = pcall(function() return owner[mapped] end)
        if ok and alive(value) then return value end
    end
    ok, value = pcall(function() return owner['get_'..canonical](owner) end)
    if ok and alive(value) then return value end
    return nil
end

local function find_panel(root, name)
    local ok, panel = pcall(function()
        local kind = assert(typeof(M[name]))
        return root:GetComponentInChildren(kind, true)
    end)
    if ok then return panel, true end
    return nil, false
end

local function begin_option_search(page, canvas, view)
    local panels = {general = native_property(view, 'inteePanel', 'ASTRALIA_INTERACTION_PANEL')}
    local root = alive(canvas) and canvas or page
    local queried
    panels.beyond, queried = find_panel(root, 'MonoBeyondOptionInteePanel')
    local general_queried = alive(panels.general)
    if not general_queried then panels.general, general_queried = find_panel(root, 'MonoInteePanel') end
    local stack = {}
    if not alive(panels.beyond) and not (queried and general_queried) then
        if not root:Equals(page) then stack[1] = {node = root.transform} end
        stack[#stack + 1] = {node = page.transform, gameplay_page = true}
    end
    return {stack = stack, page = page.transform, panels = panels}
end

local function step_option_search(search)
    local stack, panels = search.stack, search.panels

    for _ = 1, 6 do
        local branch = stack[#stack]
        if not branch or panels.beyond then return panels, true end
        local node = branch.node
        if not alive(node) or (not branch.gameplay_page and node:Equals(search.page)) then
            stack[#stack] = nil
        elseif branch.child == nil then
            branch.child = 0
            if not panels.beyond then panels.beyond = component(node, 'MonoBeyondOptionInteePanel') end
            if not panels.general then panels.general = component(node, 'MonoInteePanel') end
        elseif branch.child < node.childCount then
            stack[#stack + 1] = {node = node:GetChild(branch.child)}
            branch.child = branch.child + 1
        else
            stack[#stack] = nil
        end
    end
    return panels, false
end

local function hide_object(state, control)
    if not alive(control) then return end
    local object = control.gameObject
    if not alive(object) or not object.activeSelf then return end
    state.hidden_objects = state.hidden_objects or {}
    local tracked = false
    for _, previous in ipairs(state.hidden_objects) do
        if alive(previous) and previous:Equals(object) then tracked = true break end
    end
    if not tracked then state.hidden_objects[#state.hidden_objects + 1] = object end
    object:SetActive(false)
end

local voice_controls = {
    {'voiceEntry', 'ASTRALIA_CHAT_VOICE_ENTRY'},
    {'btnVoice', 'ASTRALIA_CHAT_VOICE_BUTTON'},
    {'btnMic', 'ASTRALIA_CHAT_MIC_BUTTON'},
    {'btnVoiceSettingPS', 'ASTRALIA_CHAT_VOICE_SETTING'},
}

local function refresh_stage_chrome(state)
    local view = state.stage_view
    if not alive(view) then
        view = component(state.page, 'MonoInLevelMainPage')
        state.stage_view = view
    end
    local expansion = native_property(view, 'beyondExpansionInLevel', 'ASTRALIA_STAGE_EXPANSION')
    if not alive(expansion) then
        expansion = state.stage_expansion
        if not alive(expansion) then
            expansion = find_panel(state.page, 'MonoBeyondExpansionInLevel')
            state.stage_expansion = expansion
        end
    end

    hide_object(state, native_property(expansion, 'BtnVoiceGrp', ''))
    local chat = native_property(view, 'activeChatDisplayer', 'ASTRALIA_ACTIVE_CHAT')
        or native_property(view, 'chatDisplayer', 'ASTRALIA_MAIN_CHAT')
    if alive(chat) then
        for _, property in ipairs(voice_controls) do
            hide_object(state, native_property(chat, property[1], property[2]))
        end
    end
end

local function accessor(row)
    for _, field in ipairs({'ASTRALIA_OPTION_TEXT', 'text'}) do
        if field ~= '' then
            local function get() return row[field] end
            local ok, value = pcall(get)
            if ok and type(value) == 'string' then
                return {owner=row, get=get, set=function(s) row[field]=s end}
            end
        end
    end
    local function read() return row:get_text() end
    local ok, value = pcall(read)
    if ok and (value == nil or type(value) == 'string') then
        return {owner=row, get=read, set=function(s) row:set_text(s) end}
    end
end

local function action_panel(state)
    local view = state.stage_view
    if not alive(view) then
        view = component(state.page, 'MonoInLevelMainPage')
        state.stage_view = view
    end
    return native_property(view, 'actionPanelContainer', 'ASTRALIA_ACTION_PANEL')
end

local function visibility(node)
    local groups = {}
    local cursor = node
    while alive(cursor) do
        local group = component(cursor, 'CanvasGroup')
        if alive(group) then
            groups[#groups+1] = group
            if group.ignoreParentGroups then break end
        end
        cursor = cursor.parent
    end
    return function()
        if not alive(node) or not node.gameObject.activeInHierarchy then return false end
        for _, group in ipairs(groups) do
            if alive(group) and group.alpha <= 0 then return false end
        end
        return true
    end
end

local function option_in_panel(panel, titles)
    if not alive(panel) then return end
    return visit(panel.transform, function(item)
        local row = component(item, 'MonoPickupListItem')
        if not alive(row) then return end
        local visible = visibility(item)
        if not visible() then return end
        local bound = accessor(row)
        local key = native_property(row, 'keyContainer', 'ASTRALIA_OPTION_KEY_CONTAINER')
        local button = native_property(row, 'actionButton', 'ASTRALIA_OPTION_ACTION_BUTTON')
        local root = alive(button) and button.transform or item
        local direct = native_property(row, 'textItem', '')
        local text = direct or visit(root, function(child)
            if alive(key) and child:IsChildOf(key) then return end
            local name = (child.gameObject.name or ''):lower():gsub('[^a-z]', '')
            if name == 'textitem' or name == 'txtitem' then
                return component(child, 'Text') or component(child, 'SimpleText')
            end
        end, true)
        if not bound and alive(text) then bound = accessor(text) end
        if not bound then return end
        local value = bound.get() or ''
        if value:find('%S') then
            local known = false
            for _, name in ipairs(titles) do if name == value then known = true break end end
            if not known then return end
        end
        bound.visible, bound.panel, bound.label, bound.row = visible, panel, text, row
        bound.direct = direct
        if alive(text) then bound.label_visible = visibility(text.transform) end
        return bound
    end)
end

local function clear_written(written, current)
    local keep = false
    if alive(written.owner) and not (current and written.owner:Equals(current.owner)) then
        local value = written.get() or ''
        if value == written.title then written.set(written.original) end
        keep = value == written.title or not value:find('%S')
    end
    if alive(written.label) and not (current and written.label:Equals(current.label)) then
        if written.label.text == written.title then written.label.text = written.original end
    end
    return keep
end

local function clean_pool(state, current)
    local pool = state.released_rows
    if not pool then return end
    for index = #pool, 1, -1 do
        if not clear_written(pool[index], current) then table.remove(pool, index) end
    end
    if #pool == 0 then state.released_rows = nil end
end

local function release_option_title(state)
    local written = state.training_option_text
    state.training_option_text = nil
    if written then
        state.released_rows = state.released_rows or {}
        table.insert(state.released_rows, written)
    end
    clean_pool(state)
end

local function set_option_title(state, title, titles, allow_general)
    local panels = state.option_panels
    local previous = state.training_option_text
    local text
    if title and panels then
        local renderer = previous and native_property(previous.row, 'textItem', '')
        if previous and alive(previous.owner) and previous.visible()
            and (not previous.label or alive(previous.label))
            and ((not renderer and not previous.direct) or (renderer and renderer:Equals(previous.label)))
            and alive(previous.panel) and (previous.panel:Equals(panels.beyond)
                or (allow_general and previous.panel:Equals(panels.general))) then
            text = previous
        elseif previous or not state.next_row_lookup or U.Time.frameCount >= state.next_row_lookup then
            text = option_in_panel(panels.beyond, titles) or (allow_general and option_in_panel(panels.general, titles))
            state.next_row_lookup = not text and U.Time.frameCount + 6 or nil
        end
    else
        state.next_row_lookup = nil
    end
    if not title or (previous and (previous ~= text or previous.title ~= title)) then
        release_option_title(state)
        previous = nil
    end
    if title then clean_pool(state, text) end
    if not text then return false end
    local current = text.get() or ''

    if current:find('%S') and not (previous and current == previous.title) then
        local known = false
        for _, name in ipairs(titles) do if current == name then known = true break end end
        if not known then release_option_title(state); return false end
    end

    text.original = previous and previous.original or (current:find('%S') and '' or current)
    text.title = title
    state.training_option_text = text
    if current ~= title then text.set(title) end
    if text.label then
        if text.label.enabled and text.label_visible() and not (text.label.text or ''):find('%S') then
            text.label.text = title
        end
        return text.label.enabled and text.label_visible() and text.label.text == title
    end

    return false
end

local function mount(state, page)
    local frame = U.Time.frameCount
    if state.scene_hud_next and frame < state.scene_hud_next then return false end
    state.scene_hud_next = frame + 30

    local view = component(page, 'MonoInLevelMainPage')
    state.stage_view = view
    local map = native_property(view, 'miniMap', 'ASTRALIA_MINIMAP_PROPERTY')
        or visit(page.transform, function(node) return component(node, 'MonoMiniMap') end, true)
    if not alive(map) then
        state.map_attempts = (state.map_attempts or 0) + 1
        assert(state.map_attempts < 12, '')
        return false
    end

    local object = map.gameObject
    assert(alive(object) and not page.transform:IsChildOf(map.transform), '')
    if object.activeSelf then
        object:SetActive(false)
        state.hidden_minimap = object
    end
    return true
end

local function restore(state)
    release_option_title(state)
    state.released_rows = nil
    state.stage_expansion = nil
    if alive(state.hidden_minimap) then state.hidden_minimap:SetActive(true) end
    for _, object in ipairs(state.hidden_objects or {}) do
        if alive(object) then object:SetActive(true) end
    end
    state.stage_view = nil
    state.hidden_minimap, state.hidden_objects = nil, nil
    state.scene_hud_next, state.scene_hud_loaded, state.scene_hud_error, state.map_attempts = nil, nil, nil, nil
end

local previous = rawget(_G, '__astralia_training_scene_hud')
local hud = rawget(_G, '__astralia_training_native_hud')
if previous and hud then
    local ok, problem = pcall(previous.restore, hud)
end

rawset(_G, '__astralia_training_scene_hud', {
    mount = mount, restore = restore, visit = visit,
    action_panel = action_panel, visibility = visibility,
    begin_option_search = begin_option_search, step_option_search = step_option_search,
    set_option_title = set_option_title, release_option_title = release_option_title,
    refresh_stage_chrome = refresh_stage_chrome,
})
