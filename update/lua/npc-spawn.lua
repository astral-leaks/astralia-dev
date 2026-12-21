local id = tonumber('ASTRALIA_NPC_ID')
local scene = tonumber('ASTRALIA_NPC_SCENE')
local x = tonumber('ASTRALIA_NPC_X')
local y = tonumber('ASTRALIA_NPC_Y')
local z = tonumber('ASTRALIA_NPC_Z')
local ok, err = pcall(function()
    assert(id and scene and x and y and z, '')
    local v = CS.UnityEngine.Vector3
    local meta = CS.MoleMole.ExtMetaInfo()
    meta.isOrphan = true

    local context = CS.MoleMole.NpcActor()
    context.alias = 'astraliaNpc_'..tostring(id)
    context.metaPath = 'Actor/Npc/NpcFSMBehaviour'
    local actor = CS.MoleMole.ActorUtils.CreateNpcActor(
        id, v(x,y,z), v(0,0,0), 0, context, scene, 0, 0, true, true, meta)
    assert(actor ~= nil, '')

end)
