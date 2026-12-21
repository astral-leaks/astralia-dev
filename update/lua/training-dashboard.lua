local U = CS.UnityEngine

local elements = {
    {name = 'Phys', index = 1, rgb = {0.91, 0.93, 0.96}},
    {name = 'Pyro', index = 2, rgb = {1.00, 0.59, 0.51}},
    {name = 'Hydro', index = 3, rgb = {0.51, 0.76, 1.00}},
    {name = 'Electro', index = 4, rgb = {0.85, 0.66, 1.00}},
    {name = 'Cryo', index = 5, rgb = {0.62, 0.91, 1.00}},
    {name = 'Anemo', index = 7, rgb = {0.44, 0.90, 0.78}},
    {name = 'Geo', index = 8, rgb = {1.00, 0.79, 0.43}},
    {name = 'Dendro', index = 6, rgb = {0.69, 0.89, 0.44}},
}

local function grouped(value)
    local whole = string.format('%.0f', value)
    return whole:reverse():gsub('(%d%d%d)', '%1,'):reverse():gsub('^,', '')
end

local function compact_number(value, digits)
    if math.abs(value) < 10^digits then return grouped(value) end
    for _, unit in ipairs({{1e12, 'T'}, {1e9, 'B'}, {1e6, 'M'}}) do
        if math.abs(value) >= unit[1] then
            return (string.format('%.1f', value / unit[1]):gsub('%.0$', ''))..unit[2]
        end
    end
    return grouped(value)
end

local function build_dashboard(state, style)
    local white = U.Color.white
    local accent = U.Color(0.63, 0.88, 1, 1)
    local muted = U.Color(0.80, 0.87, 0.93, 1)
    local root
    local detail_objects = {}
    local detailed = false
    local function label(name, caption, x, y, width, size, color)
        local object = U.GameObject(name)
        if not root then state.readout = object end
        local control = object:AddComponent(typeof(style.kind))
        local rect = assert(control.rectTransform, '')
        rect:SetParent(root or style.parent, false)
        if detailed then detail_objects[#detail_objects + 1] = object end
        if style.kind == U.UI.SimpleText then
            local template = style.template
            control.shader = template.shader
            control.outlineEnabled = template.outlineEnabled
            control.outlineColor = template.outlineColor
            control.outlineDistance = template.outlineDistance
        end
        control.font = style.font
        control.fontSize = size
        control.color = color
        control.raycastTarget = false
        control.maskable = false
        control.canvasRenderer:SetAlpha(1)
        control.text = caption
        rect:SetAsLastSibling()
        local anchor = root and U.Vector2(0, 1) or U.Vector2(0, 0.78)
        rect.anchorMin, rect.anchorMax = anchor, anchor
        rect.pivot = U.Vector2(0, 1)
        rect.anchoredPosition = U.Vector2(root and x or 40, -y)
        rect.sizeDelta = U.Vector2(width, size + 12)
        if not root then root = rect end
        return control
    end

    local w = {party = {}, stats = {}, elements = {}}
    w.average = label('astraliaTrainingDps', '', 0, 0, 420, 29, white)
    w.status = label('State', '', 258, 8, 105, 15, accent)
    w.total = label('Damage', '', 0, 45, 190, 16, white)
    w.time = label('Elapsed', '', 197, 45, 112, 15, muted)
    w.hits = label('Hits', '', 325, 45, 130, 15, muted)
    w.recent = label('Rolling DPS', '', 0, 68, 178, 15, muted)
    w.peak = label('Peak DMG', '', 178, 68, 145, 15, muted)
    w.maximum = label('Max Hit', '', 325, 68, 175, 15, muted)
    detailed = true
    label('Party Heading', 'Party breakdown', 0, 108, 156, 17, accent)
    label('Party Share', 'Share', 160, 110, 66, 13, muted)
    label('Reaction Heading', 'Top reaction', 226, 110, 135, 13, muted)
    for index = 1, 5 do
        local y = 136 + (index - 1) * 19
        w.party[index] = {
            label('Member Damage', '', 57, y, 102, 14, white),
            label('Reactions', '', 226, y, 130, 14, muted),
            label('Contribution', '', 160, y, 62, 14, white),
            label('Member', index <= 4 and ('Slot '..index) or 'Other', 0, y, 56, 14, muted),
            label('More Reactions', '', 357, y, 55, 13, muted),
        }
    end
    label('Character Heading', 'Active loadout', 0, 240, 180, 17, accent)
    w.crit_rate = label('Critical Rate', '', 188, 267, 144, 14, white)
    w.crit_damage = label('Critical Damage', '', 188, 287, 144, 14, white)
    for index = 1, 4 do
        local x = index <= 2 and 0 or 332
        w.stats[index] = label('Character Stat', '', x, 267 + ((index - 1) % 2) * 20, 178, 14, white)
    end
    label('Element Heading', 'Element matchup', 0, 320, 177, 17, accent)
    w.target = label('Target Heading', '', 188, 321, 171, 14, muted)
    label('Bonus Heading', 'DMG+', 104, 346, 61, 13, muted)
    label('Resistance Heading', 'RES', 164, 346, 62, 13, muted)
    label('Bonus Heading', 'DMG+', 333, 346, 61, 13, muted)
    label('Resistance Heading', 'RES', 393, 346, 62, 13, muted)
    for slot, element in ipairs(elements) do
        local x = slot <= 4 and 0 or 229
        local y = 365 + ((slot - 1) % 4) * 18
        local color = U.Color(element.rgb[1], element.rgb[2], element.rgb[3], 1)
        w.elements[slot] = {
            label(element.name..' DMG', '', x + 104, y, 60, 14, color),
            label(element.name..' RES', '', x + 164, y, 60, 14, color),
        }
        label(element.name, element.name, x, y, 100, 14, color)
    end
    state.widgets = w
    state.label = w.average
    detailed = false
    state.create_interaction = function()
        local control = label('Training Console Action', '', 0, 0, 170, 24, white)
        control.gameObject:SetActive(false)
        return control
    end
    local toggle
    local ready = pcall(function()
        toggle = label('Toggle analysis details', 'Hide detail', 365, 8, 118, 14, accent)
        local button = toggle.gameObject:AddComponent(typeof(U.UI.Button))
        button.targetGraphic = toggle
        button.onClick:AddListener(function()
            state.compact = not state.compact
            for _, object in ipairs(detail_objects) do object:SetActive(not state.compact) end
            toggle.text = state.compact and 'Show detail' or 'Hide detail'
        end)
        toggle.raycastTarget = true
        state.compact = false
    end)
    if not ready and toggle then U.Object.Destroy(toggle.gameObject) end
end

local reaction_names = {
    'Vape', 'Melt', 'Aggr.', 'Spread', 'Burn', 'Overload', 'Supercond.', 'Shatter',
    'Swirl', 'EC', 'Hyperbloom', 'Bloom', 'Burgeon', 'Lunar', 'Stellar',
}
local function stat(row, index, multiplier, suffix)
    local value = tonumber(row[index])
    if not value then return '-' end
    if suffix then return (string.format('%.1f', value * multiplier):gsub('%.0$', ''))..suffix end
    return grouped(value)
end

local function draw_dashboard(state, phase, contributors, avatar_stats, target_stats)
    local w = state.widgets

    w.displayed = w.displayed or {}
    local function display(label, value)
        if w.displayed[label] == value then return end
        label.text = value
        w.displayed[label] = value
    end
    local dps = state.seconds > 0 and state.damage / state.seconds or 0
    display(w.status, state.active and 'Running' or (phase == 'done' and 'Result' or 'Ready'))
    display(w.average, compact_number(dps, 9)..' DPS')
    display(w.total, 'DMG '..compact_number(state.damage, 10))
    display(w.time, string.format('%.2f s', state.seconds))
    display(w.recent, '5s DPS '..compact_number(state.recent, 9))
    display(w.peak, 'Peak 1s '..compact_number(state.peak, 9))
    display(w.hits, 'Hits '..compact_number(state.hits, 9))
    display(w.maximum, 'Max Hit '..compact_number(state.max_hit, 9))
    for index, member in ipairs(contributors) do
        local damage = tonumber(member[1]) or 0
        local ratio = state.damage > 0 and math.min(1, damage / state.damage) or 0
        display(w.party[index][1], compact_number(damage, 9))
        display(w.party[index][3], string.format('%.1f%%', 100 * ratio))
        local reactions = {}
        for id, name in ipairs(reaction_names) do
            local count = tonumber(member[id + 3]) or 0
            if count > 0 then reactions[#reactions + 1] = {count, id, name..' x'..count} end
        end
        table.sort(reactions, function(a,b) return a[1] == b[1] and a[2] < b[2] or a[1] > b[1] end)
        display(w.party[index][2], reactions[1] and reactions[1][3] or '')
        display(w.party[index][5], #reactions > 1 and ('+'..(#reactions - 1)) or '')
    end
    display(w.stats[1], 'ATK '..stat(avatar_stats, 1)..'  /  Base '..stat(avatar_stats, 2))
    display(w.stats[2], 'DEF '..stat(avatar_stats, 3)..'  /  Base '..stat(avatar_stats, 4))
    display(w.stats[3], 'EM '..stat(avatar_stats, 8))
    display(w.stats[4], 'ER '..stat(avatar_stats, 7, 100, '%'))
    display(w.crit_rate, 'CRIT Rate '..stat(avatar_stats, 5, 100, '%'))
    display(w.crit_damage, 'CRIT DMG '..stat(avatar_stats, 6, 100, '%'))
    display(w.target, 'Target Lv. '..(target_stats[1] or '-'))
    for slot, element in ipairs(elements) do
        local index = element.index
        display(w.elements[slot][1], stat(avatar_stats, index + 8, 100, '%'))
        display(w.elements[slot][2], stat(target_stats, index + 1, 1, '%'))
    end
end

rawset(_G, '__astralia_training_dashboard', {build=build_dashboard, draw=draw_dashboard})
