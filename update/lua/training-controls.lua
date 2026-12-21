local U = CS.UnityEngine
local M = CS.MoleMole

local console_range_squared = 3 * 3

local function alive(object)
    return object and not object:Equals(nil)
end

local function component_type(kind)
    local ok, result = pcall(typeof, kind)
    if ok then return result end
end

local function bind(state, titles, stations, decoration, stop_available)
    local function key_label(parent, key)
        if not alive(parent) then return end
        for _, class in ipairs({'Text', 'SimpleText'}) do
            local kind = component_type(U.UI[class])
            if kind then
                local ok, labels = pcall(function() return parent:GetComponentsInChildren(kind, false) end)
                if ok and labels then
                    for index = 0, labels.Length - 1 do
                        local label = labels[index]
                        if label.enabled and label.text == key then return label end
                    end
                end
            end
        end
    end

    local function nearest_title()
        if not alive(state.page) then return end

        local title, nearest = nil, console_range_squared
        if not state.active and state.page.activeInHierarchy and M.ActorUtils.GetLocalAvatarConfigId() ~= 0 then
            local position = M.ActorUtils.GetAvatarPos()
            if position then
                for index, name in ipairs(titles) do
                    local group = (index - 1) * 3
                    local x, z = tonumber(stations[group + 1]), tonumber(stations[group + 3])
                    if name ~= '' and x and z then
                        local distance = (position.x - x)^2 + (position.z - z)^2
                        if distance <= nearest then title, nearest = name, distance end
                    end
                end
            end
        end
        return title
    end

    local function update_option(title)
        local label = state.interaction
        local scene_hud = rawget(_G, '__astralia_training_scene_hud')
        local ok, shown = pcall(function()
            return scene_hud and scene_hud.set_option_title(state, title, titles, title ~= nil)
        end)
        if not ok then
            state.option_error, shown = shown, false
        end
        if not title or shown then
            if alive(label) then
                if label.gameObject.activeSelf then label.gameObject:SetActive(false) end
                if label.text ~= '' then label.text = '' end
            end
            return
        end
        if not state.create_interaction then return end
        if not alive(label) then
            label = state.create_interaction()
            state.interaction = label
        end
        local parent = state.page.transform
        if not alive(label.rectTransform.parent) or not label.rectTransform.parent:Equals(parent) then
            local rect = label.rectTransform
            rect:SetParent(parent, false)
            local anchor = U.Vector2(0.635, 0.5)
            rect.anchorMin, rect.anchorMax = anchor, anchor
            rect.pivot = U.Vector2(0, 0.5)
            rect.anchoredPosition = U.Vector2(4, -2)
        end
        if label.text ~= title then label.text = title end
        if not label.gameObject.activeSelf then label.gameObject:SetActive(true) end
    end

    local function scale_decoration()
        if state.active then
            state.decoration = nil
            state.decoration_attempts = nil
            return
        end
        if #decoration ~= 5 or alive(state.decoration) then return end
        local expected = U.Vector3(tonumber(decoration[3]), tonumber(decoration[4]), tonumber(decoration[5]))
        for _, name in ipairs({decoration[1], decoration[1]..'(Clone)'}) do
            local object = U.GameObject.Find(name)
            if alive(object) and U.Vector3.Distance(object.transform.position, expected) < 0.1 then
                local scale = tonumber(decoration[2])
                object.transform.localScale = U.Vector3(scale, scale, scale)
                state.decoration = object
                return
            end
        end
    end

    local function mount_stop_hint()
        if not stop_available or not alive(state.label) then return end
        local hud = rawget(_G,'__astralia_training_scene_hud')
        if not hud then return end
        local panel = hud.action_panel(state)
        if alive(state.stop_hint) and ((alive(state.stop_panel) and state.stop_panel:Equals(panel))
            or (not panel and not state.stop_panel))
            and (not state.stop_key or alive(state.stop_key)) then return end
        if alive(state.stop_hint) then U.Object.Destroy(state.stop_hint) end
        state.stop_hint, state.stop_visible = nil, nil
        local found = key_label(state.page, 'G')
        local parent = found and found.rectTransform or (panel and panel.transform)
        if not parent then return end
        state.stop_panel, state.stop_key = panel, found
        state.stop_visible = hud.visibility(panel and panel.transform or parent)
        local object = U.GameObject('astraliaTrainingStopHint')
        local hint = object:AddComponent(typeof(U.UI.Text))
        hint.font = state.label.font
        hint.fontSize = found and found.fontSize or 16
        hint.color = U.Color.white
        hint.alignment = found and found.alignment or state.label.alignment
        hint.raycastTarget = false
        hint.text = 'Stop'
        local rect = hint.rectTransform
        rect:SetParent(parent, false)
        local anchor = found and U.Vector2(0.5, 1) or U.Vector2(0.83, 0.045)
        rect.anchorMin, rect.anchorMax = anchor, anchor
        rect.pivot = U.Vector2(0.5, 0)
        rect.anchoredPosition = U.Vector2(0, 4)
        rect.sizeDelta = U.Vector2(found and 112 or (hint.preferredWidth or 0) + 4, 28)
        state.stop_hint = object
    end

    local function try_control(action)
        local ok, result = pcall(action)
        if ok then return result end
    end

    local function update_controls()
        if not state.page then return end

        if state.controls_frame == U.Time.frameCount and state.last_run == state.active
            and state.last_hud == state.hud_visible then return end
        state.last_run, state.last_hud = state.active, state.hud_visible
        state.controls_frame = U.Time.frameCount
        local interaction = state.interaction
        local checked, in_main = pcall(M.ActorUtils.IsInMainPage)
        if not state.page.activeInHierarchy or (checked and not in_main) then
            local scene_hud = rawget(_G, '__astralia_training_scene_hud')
            if scene_hud then try_control(function() scene_hud.release_option_title(state) end) end
            state.option_panels, state.option_search, state.next_panel_lookup = nil, nil, nil
            if alive(interaction) then
                if interaction.gameObject.activeSelf then interaction.gameObject:SetActive(false) end
                if interaction.text ~= '' then interaction.text = '' end
            end
            if alive(state.stop_hint) and state.stop_hint.activeSelf then state.stop_hint:SetActive(false) end
            state.next_lookup = nil
            return
        end
        local frame = U.Time.frameCount
        local scene_hud = rawget(_G, '__astralia_training_scene_hud')
        local title = try_control(nearest_title)
        if not title then

            state.option_search, state.next_panel_lookup = nil, nil
        elseif scene_hud and scene_hud.step_option_search then
            local function search()
                local panels = state.option_panels
                local bound = state.training_option_text
                if panels and bound and alive(bound.label) and bound.visible() and bound.label_visible() then
                    state.option_search = nil
                    return
                end

                if not state.option_search and (not panels or not alive(panels.beyond)
                    or not panels.beyond.transform.gameObject.activeInHierarchy)
                    and (not state.next_panel_lookup or frame >= state.next_panel_lookup) then
                    state.option_search = scene_hud.begin_option_search(state.page, U.GameObject.Find('Canvas'), state.stage_view)
                end
                if state.option_search then
                    local panels_found, done = scene_hud.step_option_search(state.option_search)
                    if not panels or (done and (alive(panels_found.beyond) or not alive(panels.general)
                        or not panels.general.transform.gameObject.activeInHierarchy)) then
                        state.option_panels = panels_found
                    end
                    if done then
                        state.option_search = nil
                        state.next_panel_lookup = frame + 120
                    end
                end
            end
            local ok, problem = pcall(search)
            if not ok then
                state.option_search, state.option_panels = nil, nil
                state.next_panel_lookup = frame + 60
            end
        end
        if not state.next_lookup or frame >= state.next_lookup or state.controls_active ~= state.active then
            state.controls_active = state.active
            state.next_lookup = frame + 60
            if scene_hud and scene_hud.refresh_stage_chrome then
                try_control(function() scene_hud.refresh_stage_chrome(state) end)
            end
            try_control(scale_decoration)
            if not state.active and #decoration == 5 and not alive(state.decoration) then
                state.decoration_attempts = (state.decoration_attempts or 0) + 1
                if state.decoration_attempts == 20 then  end
            end
            if state.active then
                try_control(mount_stop_hint)
                if stop_available and not alive(state.stop_hint) then
                    state.stop_hint_attempts = (state.stop_hint_attempts or 0) + 1
                    if state.stop_hint_attempts == 20 then  end
                end
            end
        end
        local ok, problem = pcall(update_option, title)
        if not ok then
            if scene_hud then try_control(function() scene_hud.release_option_title(state) end) end
            if alive(interaction) then interaction.gameObject:SetActive(false) end
        end
        local show_stop = state.active and state.hud_visible ~= false
            and state.stop_visible ~= nil and state.stop_visible()
            and (not state.stop_key or (alive(state.stop_key) and state.stop_key.enabled))
        if alive(state.stop_hint) and state.stop_hint.activeSelf ~= show_stop then
            state.stop_hint:SetActive(show_stop)
        end
    end
    return update_controls
end

rawset(_G, '__astralia_training_controls', bind)
