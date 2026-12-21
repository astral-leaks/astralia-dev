local U, M = CS.UnityEngine, CS.MoleMole
local hud = rawget(_G, '__astralia_training_native_hud')
local ok, problem = pcall(function()
    local manager_type, push = 'ASTRALIA_GEAR_PAGE_MANAGER', 'ASTRALIA_GEAR_PAGE_PUSH'
    assert(manager_type ~= '' and push ~= '', '')
    local registry = M.SingletonManager.Instance
    local manager = registry:GetSingletonInstance(manager_type)
    if not manager or manager:Equals(nil) then manager = registry:GetSingletonInstance('MoleMole.'..manager_type) end
    assert(manager and not manager:Equals(nil), '')
    local entry = CS['ASTRALIA_GEAR_ENTRY_ENUM'].MainToCharacter
    local context = CS['ASTRALIA_GEAR_CONTEXT'](entry, uint64.parse('0'), nil, false, nil, false, nil, nil)
    assert(manager[push](manager, context, true, CS['ASTRALIA_GEAR_PUSH_REASON'].None), '')
end)
if ok and hud then
    hud.gear_check_at = U.Time.frameCount + 90
    hud.gear_route = 'character page stack'
elseif not ok then

end
