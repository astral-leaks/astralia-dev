local U = CS.UnityEngine
local M = CS.MoleMole
local key = '__astralia_training_native_hud'
local start_label = 'ASTRALIA_TRAINING_START_LABEL'
local party_label = 'ASTRALIA_TRAINING_PARTY_LABEL'
local equipment_label = 'ASTRALIA_TRAINING_EQUIPMENT_LABEL'
local stop_available = 'ASTRALIA_TRAINING_STOP_URL' == '1'
local decoration = {}
for value in string.gmatch('ASTRALIA_TRAINING_DECORATION', '[^,]+') do
    decoration[#decoration + 1] = value
end
local values = {}
for value in string.gmatch('ASTRALIA_TRAINING_HUD_VALUES', '[^,]+') do
    values[#values + 1] = value
end
local function fields(csv)
    local result = {}
    for value in string.gmatch(csv, '[^,]+') do result[#result + 1] = value end
    return result
end
local target_stats = fields('ASTRALIA_TRAINING_TARGET_STATS')
local stations = fields('ASTRALIA_TRAINING_STATIONS')
local avatar_stats = fields('ASTRALIA_TRAINING_AVATAR_STATS')
local contributors = {
    fields('ASTRALIA_TRAINING_MEMBER_1'), fields('ASTRALIA_TRAINING_MEMBER_2'), fields('ASTRALIA_TRAINING_MEMBER_3'),
    fields('ASTRALIA_TRAINING_MEMBER_4'), fields('ASTRALIA_TRAINING_MEMBER_5'),
}

local function alive(object)
    return object and not object:Equals(nil)
end

local function cancel_task(state)
    local actor, tick = state.actor, state.scheduled
    state.actor, state.scheduled, state.schedule = nil, nil, nil
    if actor and tick then pcall(function() actor:UnCallFunc(tick) end) end
end

local function destroy(state)
    cancel_task(state)
    local scene_hud = rawget(_G, '__astralia_training_scene_hud')
    if scene_hud then pcall(scene_hud.restore, state) end
    if alive(state.timer_object) then U.Object.Destroy(state.timer_object) end
    if alive(state.readout) then U.Object.Destroy(state.readout) end
    if alive(state.stop_hint) then U.Object.Destroy(state.stop_hint) end
    local interaction = state.interaction or (state.widgets and state.widgets.interaction)
    if alive(interaction) then
        interaction.gameObject:SetActive(false)
        U.Object.Destroy(interaction.gameObject)
    end
    state.interaction = nil
    state.stop_hint, state.decoration, state.next_lookup = nil, nil, nil
    state.stop_visible, state.stop_panel, state.stop_key = nil, nil, nil
    state.option_panels, state.next_panel_lookup, state.next_controls_at = nil, nil, nil
    state.option_search = nil
    state.controls_frame, state.controls_active, state.next_row_lookup = nil, nil, nil
    state.timer_seen, state.next_timer_lookup, state.timer_issue = nil, nil, nil
    state.decoration_attempts, state.stop_hint_attempts = nil, nil
    state.font = nil
    state.control_errors = nil
    state.timer_object, state.timer, state.readout, state.label = nil, nil, nil, nil
    state.widgets, state.create_interaction = nil, nil
    state.hud_canvas = nil
    state.hud_style = nil
    state.page, state.scene, state.mounted = nil, nil, nil
end

local function active_scene()
    local ok, handle = pcall(function()
        return U.SceneManagement.SceneManager.GetActiveScene().handle
    end)
    if ok then return handle end
end


local function find_renderer(root, class, require_active_canvas)
    local label_type = U.UI[class]
    if not label_type then return end
    local ok, labels = pcall(function() return root:GetComponentsInChildren(typeof(label_type), true) end)
    if not ok or not labels then return end
    for index = 0, labels.Length - 1 do
        local label = labels[index]
        if alive(label.font) and (not require_active_canvas
            or (label.enabled and label.gameObject.activeInHierarchy and alive(label.canvas))) then
            return label, label_type
        end
    end
end

local function dashboard_style(page, timer)

    local canvas
    local function candidate(root, class, active)
        if not alive(root) then return end
        local text, kind = find_renderer(root, class, active)
        if text then return text, kind end
        local scene_hud = rawget(_G, '__astralia_training_scene_hud')
        if not scene_hud then return end
        text = scene_hud.visit(root.transform, function(node)
            local ok, label = pcall(function() return node:GetComponent(class) end)
            if ok and alive(label) and alive(label.font) and (not active or label.enabled) then return label end
        end, not active)
        if alive(text) then return text, U.UI[class] end
    end
    local template, kind = candidate(page, 'SimpleText', true)
    if not template then template, kind = candidate(timer, 'SimpleText', false) end
    if not template then template, kind = candidate(page, 'Text', true) end
    if not template then template, kind = candidate(timer, 'Text', false) end
    assert(alive(template), '')
    if alive(template.canvas) then canvas = template.canvas end
    if not alive(canvas) then
        local at = page.transform
        while alive(at) and not alive(canvas) do
            canvas = at:GetComponent('Canvas')
            at = at.parent
        end
    end
    assert(alive(canvas), '')
    local root = canvas.rootCanvas
    if not alive(root) then root = canvas end
    return {font = template.font, parent = root.transform, canvas = root, template = template, kind = kind}
end

local state = rawget(_G, key)

if state and state.enabled and values[1] ~= 'hide' then destroy(state) end
if values[1] == 'hide' then
    if state then
        state.enabled = false
        destroy(state)
    end
    return
end

state = state or {}
rawset(_G, key, state)
state.enabled = true
state.hud_visible = values[8] ~= '0'
state.active = values[1] == 'run'
state.seconds = (tonumber(values[2]) or 0) / 1000
state.damage = tonumber(values[3]) or 0
state.hits = tonumber(values[4]) or 0
state.max_hit = tonumber(values[5]) or 0
state.recent = tonumber(values[6]) or 0
state.peak = tonumber(values[7]) or 0

local function mount(page)
    state.page = page
    state.scene = active_scene()
    if not alive(state.timer_object) then
        local plugin = assert(page:GetComponent('MonoPrefabPlugin'), '')
        local instance = assert(plugin:GetInstanceAndEnable('DungeonCountDown', false), '')
        local object = instance.gameObject
        local controller = assert(object:GetComponent('MonoDungeonCountDown'), '')
        controller.valid = true
        controller.enabled = false
        local animator = object:GetComponent('Animator')
        if animator then animator.enabled = false end

        local group = object:GetComponent('CanvasGroup') or object:AddComponent(typeof(U.CanvasGroup))
        group.alpha, group.blocksRaycasts = 1, false
        object.transform:SetParent(page.transform, false)
        local timer_rect = object:GetComponent('RectTransform')
        timer_rect.anchorMin = U.Vector2(0.5, 1)
        timer_rect.anchorMax = U.Vector2(0.5, 1)
        timer_rect.pivot = U.Vector2(0.5, 1)
        timer_rect.anchoredPosition = U.Vector2(0, -104)
        for _, path in ipairs({'Time/Layout/Text_MS', 'Time/AddTime', 'Time/Pause', 'ImgLight', 'ImgRedLight'}) do
            local child = object.transform:Find(path)
            if child then child.gameObject:SetActive(false) end
        end
        state.timer_object, state.timer = object, controller
        object:SetActive(state.active and state.hud_visible)
    end

end

local function draw()
    if not state.enabled then return end
    local page = state.page
    if not alive(page) then page = U.GameObject.Find('Canvas/Pages/InLevelMainPage') end
    if not alive(page) then return end
    if not alive(state.timer_object) and
        (not state.next_timer_lookup or U.Time.frameCount >= state.next_timer_lookup) then
        local ok, issue = pcall(mount, page)
        if not ok then
            state.timer_issue, state.next_timer_lookup = issue, U.Time.frameCount + 30
        else
            state.timer_issue, state.next_timer_lookup = nil, nil
        end
    end
    local show_timer = state.active and state.hud_visible
    if alive(state.timer_object) and state.timer_object.activeSelf ~= show_timer then state.timer_object:SetActive(show_timer) end
    if show_timer and alive(state.timer) and not state.timer_seen then
        state.timer_seen = math.floor(state.seconds)
        state.timer:SetCountdownText(state.timer_seen)
    end
    local dashboard = assert(rawget(_G, '__astralia_training_dashboard'), '')
    if not alive(state.label) then
        state.render_phase = 'select native text renderer'
        local style = dashboard_style(page, state.timer_object)
        state.font = style.font
        state.hud_canvas = style.canvas
        state.hud_style = style
        state.render_phase = 'create detail labels on game canvas'
        dashboard.build(state, style)
    end
    if alive(state.readout) and state.readout.activeSelf ~= state.hud_visible then
        state.readout:SetActive(state.hud_visible)
    end
    if not state.hud_visible then return end
    state.render_phase = 'update detail values'
    dashboard.draw(state, values[1], contributors, avatar_stats, target_stats)
end

local bind_controls = rawget(_G, '__astralia_training_controls')
local update_controls = bind_controls and bind_controls(state, {start_label, party_label, equipment_label}, stations, decoration, stop_available)
local function mount_scene_hud()
    if not alive(state.page) or not alive(state.label) or state.scene_hud_error or state.scene_hud_loaded then return end
    local scene_hud = rawget(_G, '__astralia_training_scene_hud')
    if not scene_hud then
        state.scene_hud_error = 'stage presentation module was not received'

        return
    end
    local ok, changed = pcall(scene_hud.mount, state, state.page)
    if ok then state.scene_hud_loaded = changed else
        state.scene_hud_error = changed

    end
end
state.render = function()
    if not state.enabled then return end
    state.render_frame = U.Time.frameCount
    if state.gear_check_at then
        local page = U.GameObject.Find('Canvas/Pages/CharacterPage')
        if alive(page) and page.activeInHierarchy then
            state.gear_check_at = nil
        elseif U.Time.frameCount >= state.gear_check_at then
            state.gear_check_at = nil

        end
    end
    local current_scene = active_scene()
    local page = state.page
    local replaced = page and not alive(page)
    if page and not replaced and not page.activeInHierarchy then
        local live = U.GameObject.Find('Canvas/Pages/InLevelMainPage')
        replaced = alive(live) and not page:Equals(live)
    end
    if replaced or (state.scene and current_scene and state.scene ~= current_scene) then

        destroy(state)
        state.scene, state.dirty, state.retry = current_scene, true, 0
    end
    if state.page and update_controls then
        local ok, error = pcall(update_controls)
        if not ok and state.controls_callback_error ~= error then
            state.controls_callback_error = error

        end
    end
    if alive(state.timer) and state.active and state.hud_visible and state.hits > 0 then
        local seconds = math.floor(state.seconds + math.max(0, (U.Time.realtimeSinceStartup or 0) - state.clock_sample))
        if seconds ~= state.timer_seen then
            state.timer:SetCountdownText(seconds)
            state.timer_seen = seconds
        end
    end
    mount_scene_hud()
    if not state.dirty and alive(state.label) and (alive(state.timer_object)
        or (state.next_timer_lookup and U.Time.frameCount < state.next_timer_lookup)) then return end
    if not alive(state.label) then
        state.retry = (state.retry or 0) + 1
        if state.retry > 1 and state.retry % 30 ~= 0 then return end
    end
    local ok, problem = pcall(draw)
    state.dirty = not ok or not alive(state.label)
    if not ok then
        if not alive(state.label) and alive(state.readout) then
            U.Object.Destroy(state.readout)
            state.readout = nil
        end
        if state.problem ~= problem then
            state.problem = problem

        end
    elseif alive(state.label) and not state.mounted then
        state.mounted = true
        state.next_lookup = nil
        if update_controls then pcall(update_controls) end
        mount_scene_hud()

    end
end
state.apply = function(metrics, attrs, one, two, three, four, unknown)
    if not state.enabled then return end
    values = fields(metrics)
    state.hud_visible = values[8] ~= '0'
    avatar_stats = fields(attrs)
    contributors = {fields(one), fields(two), fields(three), fields(four), fields(unknown)}
    state.active = values[1] == 'run'
    state.seconds = (tonumber(values[2]) or 0) / 1000
    state.clock_sample = U.Time.realtimeSinceStartup or 0
    if not state.active then state.timer_seen = nil end
    state.damage = tonumber(values[3]) or 0
    state.hits = tonumber(values[4]) or 0
    state.max_hit = tonumber(values[5]) or 0
    state.recent = tonumber(values[6]) or 0
    state.peak = tonumber(values[7]) or 0
    state.dirty = true
    state.render()
end
state.dirty = true
state.clock_sample = U.Time.realtimeSinceStartup or 0
state.timer_seen = nil
state.retry = 0

local function subscribe()
    if state.hooked or state.scheduled then return end
    local function dispatch() state.render() end
    local ok, err = pcall(function() U.Canvas.add_willRenderCanvases(dispatch) end)
    if not ok then ok, err = pcall(function() U.Canvas.willRenderCanvases('+', dispatch) end) end
    state.hooked = ok
    if ok then return end
    local scheduling = false
    local function tick()
        if not state.enabled or state.scheduled ~= tick then return end
        if scheduling then
            state.scheduled = nil
            return
        end
        local success, problem = pcall(state.render)
        if not success and state.tick_error ~= problem then
            state.tick_error = problem

        end
        if state.enabled and state.scheduled == tick then state.schedule() end
    end
    state.schedule = function()
        local actor = rawget(_G, 'globalActor')
        scheduling = true
        local called, handle = pcall(function() return actor:CallDelay(0, tick) end)
        scheduling = false
        if called and handle and handle ~= -1 and state.scheduled == tick then
            state.actor = actor
            return
        end
        cancel_task(state)
        if not state.schedule_issue then
            state.schedule_issue = true

        end
    end
    state.scheduled = tick
    state.schedule()
end
state.scheduled, state.schedule_issue = nil, nil
state.refresh = function()
    local frame = U.Time.frameCount
    local stalled = state.checked_frame == state.render_frame
    state.checked_frame = state.render_frame
    if state.render_frame == frame or (not stalled and state.render_frame == frame - 1) then return end

    if not state.hooked and (stalled or not state.scheduled) then
        cancel_task(state)
        subscribe()
    end
    if stalled and not alive(state.label) then state.retry = 0 end
    state.render()
    state.checked_frame = frame
end
subscribe()
state.render()
