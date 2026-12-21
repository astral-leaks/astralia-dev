local function shellManager()
    local M = CS.MoleMole
    local mgr = M.BaseActor().actMgr
    assert(mgr, '')
    local bridge = astraliaQuestShell or {}
    astraliaQuestShell = bridge
    local wrapped = bridge.wrapped or {}
    bridge.wrapped = wrapped
    function bridge:GetRealAlias(alias,parent) return alias..parent end
    function bridge:GetActorInternal(key)
        local native = mgr:GetActor(key)
        if not native and wrapped[key] and wrapped[key].actorData then
            return wrapped[key]
        end
        if not native then wrapped[key]=nil; return end
        if wrapped[key] and wrapped[key].uActor == native then return wrapped[key] end
        local a = {uActor=native}
        function a:IsValid() return self.uActor.entity ~= nil end
        function a:IsHided() return false end
        function a:GetPos() return self.uActor:GetPos() end
        function a:SetPos(p) self.uActor:SetPos(CS.UnityEngine.Vector3(p.x,p.y,p.z)) end
        function a:RequestInteractionForceAlias(alias,extra,priority)
            return self.uActor:RequestInteraction(alias,extra,priority)
        end
        wrapped[key]=a
        return a
    end

    function bridge:CreateQuestActor() end
    function bridge:DestroyActor(key)
        local a = wrapped[key]
        if a then a.uActor:Destroy(false); wrapped[key]=nil end
    end
    function bridge:CreateLocalActorWithData(d)
        assert(d.isAutoStart, '')

        local function noop() end
        local proxy={alias=d.alias,isAutoStart=true,
            InvokeOnResetFreeStyle=noop,InvokeOnAbility=noop,InvokeOnInteraction=noop,
            InvokeRemoveCoroutine=noop,InvokeOnDisappear=noop,InvokeOnAppear=noop,
            InvokeOnFinalTalkFinish=noop}
        local npc=M.ActorUtils.CreateActor(proxy,M.Config.ActorType.NPC_ACTOR,d.alias,d.metaPath)
        assert(npc,'')
        proxy.uActor=npc
        local p,r,v = d.bornPos,d.bornEuler,CS.UnityEngine.Vector3
        local created = M.ActorUtils.CreateNpcActor(d.configID,v(p.x,p.y,p.z),v(r.x,r.y,r.z),
            0,npc,d.sceneID,d.roomID,d.questID,true,true,M.ExtMetaInfo())
        assert(created, '')
        local bound = self:GetActorInternal(d.alias)
        if not bound then
            bound={uActor=created,IsValid=function() return created.entity~=nil end,
                IsHided=function() return false end,GetPos=function() return created:GetPos() end}
            wrapped[d.alias]=bound
        end
        proxy.uActor=created
        if bound then bound.actorData=d; bound.proxy=proxy end
    end
    return bridge
end
local function sync()
    local manager = actorMgr or shellManager()
    local scene = sceneData and sceneData.currSceneID
    local owned = manager.astraliaQuestLocalActors or {}
    manager.astraliaQuestLocalActors = owned
    local markers = manager.astraliaQuestActorMarkers or {}
    manager.astraliaQuestActorMarkers = markers
    local stories = manager.astraliaQuestStories or {}
    manager.astraliaQuestStories = stories
    local desired = {}
    local desiredStories = {}
    local interaction
    local rows = table.concat({
        'ASTRALIA_QUEST_ACTOR_ROWS_0', 'ASTRALIA_QUEST_ACTOR_ROWS_1',
        'ASTRALIA_QUEST_ACTOR_ROWS_2', 'ASTRALIA_QUEST_ACTOR_ROWS_3',
        'ASTRALIA_QUEST_ACTOR_ROWS_4', 'ASTRALIA_QUEST_ACTOR_ROWS_5',
        'ASTRALIA_QUEST_ACTOR_ROWS_6', 'ASTRALIA_QUEST_ACTOR_ROWS_7',
    })
    for row in string.gmatch(rows, '[^;]+') do
        local fields = {}
        for field in string.gmatch(row, '[^,]+') do fields[#fields + 1] = field end
        scene = scene or tonumber(fields[4])
        if tonumber(fields[4]) == scene and fields[1] == 't' then
            local parent = tonumber(fields[6])
            interaction = {alias=manager:GetRealAlias(fields[2],parent), parent=parent,
                script=fields[5], id=parent..'_'..fields[3]..'_'..fields[7], automatic=fields[8]=='1'}
        elseif tonumber(fields[4]) == scene and fields[1] == 's' then
            desiredStories[tonumber(fields[3])] = tonumber(fields[6])
        elseif tonumber(fields[4]) == scene then
            local npc = fields[1] == 'n'
            local parent = tonumber(fields[6])
            local key = manager:GetRealAlias(fields[2], parent)
            desired[key] = {
                alias = key, configID = tonumber(fields[3]), sceneID = scene, roomID = tonumber(fields[5]),
                metaPath = npc and (fields[13] == '1' and 'Actor/Npc/NpcFSMBehaviour' or 'Actor/Npc/TempNPC')
                    or 'Actor/Gadget/'..fields[2],
                questID = parent, dataIndex = 0, bornShoesOffset = 0,
                readable = fields[14] == '1',
                bornPos = {x=tonumber(fields[7]), y=tonumber(fields[8]), z=tonumber(fields[9])},
                bornEuler = {x=tonumber(fields[10]), y=tonumber(fields[11]), z=tonumber(fields[12])},
                isNetwork = false, isAutoStart = npc, noPerform = true, isCheckHide = false,
            }
        end
    end
    scene = scene or 0
    for alias, marker in pairs(markers) do
        local data = desired[alias]
        local p = data and data.readable and data.bornPos
        if not p or scene ~= marker.scene or
            p.x ~= marker.x or p.y ~= marker.y or p.z ~= marker.z then
            pcall(function() marker.actor:RemoveIndexedEffect(alias) end)
            markers[alias] = nil
        end
    end

    local questActor
    if interaction then
        local key = tostring(interaction.parent)
        questActor = manager:GetActorInternal(key) or manager:GetActorInternal('Quest'..key)
        if not questActor and manager.astraliaQuestAttempt ~= interaction.id then
            manager.astraliaQuestAttempt = interaction.id
            manager:CreateQuestActor(key, 'Actor/Quest/'..interaction.script, interaction.parent, interaction.parent)
            questActor = manager:GetActorInternal(key) or manager:GetActorInternal('Quest'..key)
        end
        if questActor and questActor.uActor then
            local ok,active=pcall(function() return questActor.uActor:IsTalkDialogActive() end)
            if ok and active then manager.astraliaQuestRequested=interaction.id end
        end
    end
    for id, story in pairs(stories) do
        if not desiredStories[id] then
            pcall(function() story:CancelStoryByQuest(id) end)
            stories[id] = nil
        end
    end
    for id, parent in pairs(desiredStories) do
        if not stories[id] then
            local ok, err = pcall(function()
                local alias = tostring(parent)
                local story = manager:GetActorInternal(alias) or manager:GetActorInternal('Quest'..alias)
                if story == nil then
                    manager:CreateQuestActor(alias, 'Actor/Quest/AQ'..alias, parent, parent)
                    story = manager:GetActorInternal(alias)
                end
                assert(story and story.uActor, '')
                story:DeployStoryByQuest(id)
                stories[id] = story
            end)
        end
    end
    if desiredStories[110703600] and stories[110703600] then
        local ok, err = pcall(function()
            actorUtils.FinishGuide('GuidePaimonTeam')
        end)
    end
    for alias, actor in pairs(owned) do
        if desired[alias] == nil then
            local ok, detail = pcall(function()
                if manager:GetActorInternal(alias) == actor then manager:DestroyActor(alias, false) end
                owned[alias] = nil
            end)
        end
    end
    local ready = {}
    for alias, data in pairs(desired) do
        local ok, detail = pcall(function()
            local actor = manager:GetActorInternal(alias)
            local previous = actor and actor.actorData
            local old = previous and previous.bornPos
            local new = data.bornPos
            local facing = previous and previous.bornEuler
            if actor and owned[alias] == actor and old and
                (previous.sceneID ~= data.sceneID or previous.roomID ~= data.roomID or
                    previous.configID ~= data.configID or previous.metaPath ~= data.metaPath or
                    old.x ~= new.x or old.y ~= new.y or old.z ~= new.z or
                    (facing and (facing.x ~= data.bornEuler.x or facing.y ~= data.bornEuler.y or facing.z ~= data.bornEuler.z))) then
                manager:DestroyActor(alias, false)
                owned[alias] = nil
                actor = nil
            end

            if data.readable and (not interaction or manager.astraliaQuestRequested==interaction.id) then return end
            if actor == nil then
                if data.readable then
                    if manager.astraliaNpcAttempt==interaction.id then return end
                    manager.astraliaNpcAttempt=interaction.id
                end
                manager:CreateLocalActorWithData(data)
                local created = manager:GetActorInternal(alias)
                if created ~= actor then owned[alias] = created end
                actor = created
            end
            assert(actor and actor.uActor and actor:IsValid(), '')
            assert(actor.uActor.entity ~= nil, '')
            if data.isAutoStart and owned[alias] == actor then
                local function misplaced(p)
                    return p == nil or not (math.abs(p.y - new.y) <= 2 and
                        (p.x - new.x)^2 + (p.z - new.z)^2 <= 4)
                end
                local pos = actor:GetPos()
                if misplaced(pos) then
                    actor:SetPos(new, data.noPerform)
                    assert(not misplaced(actor:GetPos()), '')
                end
            end
            if data.isAutoStart and actor:IsHided() then
                actor:ShowSelf()
                assert(not actor:IsHided(), '')
            end
        end)

        if data.readable and not markers[alias] then
            local shown, failure = pcall(function()
                local effect = CS.MoleMole.BaseActor()
                local vector = CS.UnityEngine.Vector3
                local p = data.bornPos
                local handle = effect:PlayIndexedEffect(alias, 'Eff_Quest_SiteInteract',
                    vector(p.x,p.y,p.z), vector(0,0,0), vector(1,1,1))
                assert(handle and handle >= 0, '')
                markers[alias] = {actor=effect, scene=scene, x=p.x, y=p.y, z=p.z}
            end)
        end
        if ok then ready[#ready + 1] = alias
        else  end
    end
    table.sort(ready)
    if interaction and desired[interaction.alias] and (desired[interaction.alias].readable or interaction.automatic)
        and manager.astraliaQuestRequested ~= interaction.id then
        local actor = manager:GetActorInternal(interaction.alias)
        if questActor and questActor.uActor and actor and actor.uActor and actor.uActor.entity and actor:IsValid() then
            manager.astraliaQuestRequested = interaction.id
            local ok, err = pcall(function()
                questActor:RequestInteractionForceAlias(interaction.alias, '', true)
            end)
        else

        end
    end
end
return (pcall(sync))
