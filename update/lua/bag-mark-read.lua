local unity = CS.UnityEngine
local state = rawget(_G, '__astralia_bag_mark_read') or {}
rawset(_G, '__astralia_bag_mark_read', state)

local accessors = { ASTRALIA_BAG_ACCESSORS }
local fields = { ASTRALIA_BAG_NEW_FIELDS }
local function read(a)
    local owner = CS[a[1]]
    local ok, data = pcall(function() return owner[a[2]] end)
    if ok and data and type(data) ~= 'function' then return data end
    if a[3] and a[3] ~= '' then return owner[a[3]]() end
end
local function clear(data, field)
    local items = data[field]
    if not items then return false end
    local count = items.Count
    if count == nil then count = items:get_Count() end
    if count > 0 then items:Clear() end
    return true
end

state.refresh = function()
    local frame = unity.Time.frameCount
    if frame == state.lastFrame then return end
    state.lastFrame = frame
    local seen, found = {}, false
    for _, a in ipairs(accessors) do
        local ok, data = pcall(read, a)
        if ok and data and not seen[data] then
            seen[data] = true
            for _, name in ipairs(fields) do
                local valid, result = pcall(clear, data, name)
                if valid and result then found = true end
            end
        end
    end
    if found then
        state.loggedError = false
    elseif next(seen) and not state.loggedError then
        state.loggedError = true

    end
end

if not state.subscribed then
    state.dispatch = function() state.refresh() end
    state.subscribed = pcall(function() unity.Canvas.add_preWillRenderCanvases(state.dispatch) end)
    if not state.subscribed then
        state.subscribed = pcall(function() unity.Canvas.add_willRenderCanvases(state.dispatch) end)
    end
    if not state.subscribed then
        state.subscribed = pcall(function() unity.Canvas.willRenderCanvases('+', state.dispatch) end)
    end
    if not state.subscribed then

    end
end
state.lastFrame = nil
state.loggedError = false
state.refresh()
