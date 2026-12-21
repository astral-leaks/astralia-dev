local title, objective = 'ASTRALIA_QUEST_TITLE', 'ASTRALIA_QUEST_GOAL'
local function patch()
    local U, M = CS.UnityEngine, CS.MoleMole
    if title=='@endFade' then
        local mgr=M.BaseActor().actMgr
        local owner=mgr:GetActor(objective) or mgr:GetActor('Quest'..objective)
        if owner and owner.IsTalkDialogActive and owner:IsTalkDialogActive() then return end

        M.ActorUtils.FreeBlackScreenControl()
        M.ActorUtils.SetBlackScreenValue(1)
        return
    end
    if title == '@fade' or title == '@cut' then
        local parent,cut,route=objective:match('^(%d+),?(%d*),?(.*)$')
        if not parent then return end
        local mgr=M.BaseActor().actMgr
        local owner=mgr:GetActor(parent) or mgr:GetActor('Quest'..parent)
        assert(owner,'')
        if title=='@cut' and tonumber(cut) then
            local after
            if route=='arrival' then
                local sent=false
                after=function()
                    if sent then return end
                    sent=true

                    if owner.TryFinishCurrQuestID then
                        owner:TryFinishCurrQuestID(false,tonumber(cut))
                    else
                        M.ActorUtils.FinishQuestID(false,tonumber(cut))
                    end
                end
            elseif route~='' then
                local a={}
                for n in route:gmatch('[^,]+') do a[#a+1]=tonumber(n) end
                assert(#a==9,'')
                local sent=false
                after=function()
                    if sent then return end
                    sent=true
                    local ok,err=pcall(function()
                        local accepted=owner:TryTransmitPlayer{
                            questId=a[1],sceneId=a[2],pointId=a[3],
                            targetPos=U.Vector3(a[4],a[5],a[6]),targetEuler=U.Vector3(a[7],a[8],a[9])}
                        assert(accepted~=false,'')
                    end)
                end
            end
            owner:PlayCutsceneIndex(tonumber(cut),after,nil,nil,false,tonumber(parent))
        elseif title=='@fade' then
            owner:ShowBlackScreen(0.2,1,0.5,nil,nil,nil,'',false)
        end
        return
    end
    local old = astraliaQuestLabels or {}
    astraliaQuestLabels = old
    for text, label in pairs(old) do
        pcall(function() if text.text == label then text.text='' end end)
        old[text]=nil
    end
    if title == '' and objective == '' then return end
    local parent,text=title:match('^(%d+)|(.*)$')
    if parent then title=text end
    local book
    if U.Object then
        book=U.Object.FindObjectOfType(typeof(M.MonoQuestBook))
    else
        local canvas=U.GameObject.Find('Canvas')
        if canvas then book=canvas:GetComponentInChildren(typeof(M.MonoQuestBook),false) end
    end
    if not book or not book.gameObject.activeInHierarchy then return end
    local function fill(label,value)
        if not label or value=='' or (label.text or '')~='' then return end
        label.text=value
        old[label]=value
    end
    local function titleOrGoal(root,goalOnly)
        local labels=root:GetComponentsInChildren(typeof(U.UI.Text),false)
        for i=0,labels.Length-1 do
            local label=labels[i]
            local name=string.lower(label.gameObject.name):gsub('[ _%-]','')
            if goalOnly and (labels.Length==1 or name:find('desc') or name:find('content')) then
                fill(label,objective)
            elseif not goalOnly and (name=='questtitle' or name=='txtquesttitle' or name=='textquesttitle') then
                fill(label,title)
            elseif not goalOnly and (name=='txtquestdetail' or name=='questcontent' or name=='txtquestcontent') then
                fill(label,objective)
            end
        end
    end
    local function apply()
        if parent then
            local items=book.gameObject:GetComponentsInChildren(typeof(M.MonoQuestSelectItem),false)
            local selected=false
            for i=0,items.Length-1 do
                local item=items[i]
                if tonumber(item.mainQuestID)==tonumber(parent) then
                    if title~='' then item.title=title end
                    selected=item.isSelected
                end
            end
            if not selected then return end
            if title~='' then book.titleText=title end
        end
        titleOrGoal(book.gameObject,false)
        local content=book.subQuestContentDesc or book:get_subQuestContentDesc()
        if content then
            if parent then
                local goals=content.gameObject:GetComponentsInChildren(typeof(M.MonoQuestSubDescItem),false)
                if goals.Length==1 then fill(goals[0].desc,objective) end
            end
            titleOrGoal(content.gameObject,true)
        end
    end
    apply()
end
local ok,err=pcall(patch)
if not ok and astraliaQuestTextError~=tostring(err) then
    astraliaQuestTextError=tostring(err)

end
