local U=CS.UnityEngine
local M=CS.MoleMole
local message='ASTRALIA_STYGIAN_READY_DIGIT'
local digit=tonumber(message)
if digit or message=='hide' or message=='battle' or message=='finished' then
 rawset(_G,'__astralia_stygian_view_probe',nil)
end
local preparing=message=='prepared' or message=='finished'
local key='__astralia_stygian_ready'
local lockKey='__astralia_stygian_ready_locked'
local refreshKey='__astralia_stygian_ready_refresh'
local dashBufferKey='__astralia_stygian_dash_buffer'
local dashBufferSeconds=0.30
local readyConfig='DisableLeyLineChallengePreStartSingle'
local battleConfig='DisableLeyLineChallengeBattleSingle'
local prepareConfig='DisableLeyLineChallengePrepare'
local function clearDashBuffer()
 local pending=rawget(_G,dashBufferKey)
 rawset(_G,dashBufferKey,nil)
 if pending and pending.stop then pending.stop() end
 return pending
end
local function onRender(callback)
 local hooks=rawget(_G,'__astralia_stygian_ready_hooks')
 if not hooks then
  hooks={}
  local function dispatch()
   for job in pairs(hooks) do
    local ok,problem=pcall(job)
    if not ok then
     hooks[job]=nil

    end
   end
  end
  local ok=pcall(function()U.Canvas.add_willRenderCanvases(dispatch)end)
  if not ok then ok=pcall(function()U.Canvas.willRenderCanvases('+',dispatch)end) end
  if not ok then return end
  rawset(_G,'__astralia_stygian_ready_hooks',hooks)
 end
 hooks[callback]=true
 return function() hooks[callback]=nil end
end

local function dashDown(pending)
 for _,id in ipairs(pending.actions) do
  if pending.player:GetButtonDown(id) then return true end
 end
 return false
end
local function armDashBuffer()
 clearDashBuffer()
 local input=CS.Rewired.ReInput
 local pending={player=input.players:GetPlayer(0),actions={}}
 local actions=input.mapping.Actions
 local dash={Skill2=true,Sprint=true,SprintOrSkill3=true}
 for i=0,actions.Count-1 do
  local action=actions[i]
  if dash[action.name] then pending.actions[#pending.actions+1]=action.id end
 end
 local frame=-1
 local armedAt=U.Time.unscaledTime
 local function sample()
  if U.Time.frameCount==frame then return end
  frame=U.Time.frameCount
  if U.Time.unscaledTime-armedAt>2.25 then clearDashBuffer();return end
  if dashDown(pending) then
   pending.pressed=U.Time.unscaledTime
   if pending.tryEarlyDash then pending.tryEarlyDash() end
  end
 end
 rawset(_G,dashBufferKey,pending)
 pending.stop=onRender(sample)
 sample()
end
local function releaseDashBuffer(early)
 local pending=early and rawget(_G,dashBufferKey) or clearDashBuffer()
 if not pending or not pending.pressed or U.Time.unscaledTime-pending.pressed>dashBufferSeconds then return end

 for _,id in ipairs(pending.actions) do
  if not early and pending.player:GetButton(id) and
     pending.player:GetButtonTimePressed(id)<=U.Time.unscaledDeltaTime then return end
 end
 local page=U.GameObject.Find('Canvas/Pages/InLevelMainPage')
 if not page then return end
 local sprint=page:GetComponentInChildren(typeof(M.MonoSprintButton),true)
 local events=U.EventSystems.EventSystem.current
 if not sprint or not events then return end
 local press=U.EventSystems.PointerEventData(events)
 if sprint:OnRealPointerDown(press) then
  if early then clearDashBuffer() end
  local frame=U.Time.frameCount
  local stop
  stop=onRender(function()
   if U.Time.frameCount==frame then return end
   if stop then stop() end
   pcall(function()sprint:OnPointerUp(press)end)
  end)
  if not stop then sprint:OnPointerUp(press) end
 end
end
if message=='dash-open' then
 local pending=rawget(_G,dashBufferKey)
 if pending then
  pending.tryEarlyDash=function()pcall(releaseDashBuffer,true)end
  pending.tryEarlyDash()
 end
 return
end
local function readView(view,name,reflected)
 local ok,value=pcall(function()return view[name]end)
 if ok and value then return value end
 if reflected~='' then
  ok,value=pcall(function()return view[reflected]end)
  if ok and value then return value end
 end
 ok,value=pcall(function()return view['get_'..name](view)end)
 if ok then return value end
end
local function restore(hidden)
 for _,entry in pairs(hidden or {}) do
  local group=entry.group
  if not group:Equals(nil) then
   group.alpha=entry.alpha
   group.interactable=entry.interactable
   group.blocksRaycasts=entry.blocksRaycasts
  end
 end
end
local function hide(component,hidden)
 if not component or component:Equals(nil) then return end
 local g=component.gameObject
 local id=g:GetInstanceID()
 local entry=hidden[id]
 if not entry then
  local group=g:GetComponent('CanvasGroup') or g:AddComponent(typeof(U.CanvasGroup))
  entry={group=group,alpha=group.alpha,interactable=group.interactable,blocksRaycasts=group.blocksRaycasts}
  hidden[id]=entry
 end
 entry.group.alpha=0
 entry.group.interactable=false
 entry.group.blocksRaycasts=false
end
local function setLocks()
 local locks=rawget(_G,lockKey) or {}
 rawset(_G,lockKey,locks)

 local config=(digit and readyConfig) or (message=='battle' and battleConfig) or
              (preparing and prepareConfig) or nil
 if locks.config~=config then
  if locks.config then
   M.ActorUtils.DisableMainPageWithConfig(false,locks.config)
  end
  if config then
   M.ActorUtils.DisableMainPageWithConfig(true,config)
  end
  locks.config=config
 end
 if not digit then
  restore(locks.actionPanels)
  locks.actionPanels=nil
 end
 if message=='battle' then return end
 if message=='hide' or preparing then
  restore(locks.buttons)
  locks.buttons=nil
  if not config then rawset(_G,lockKey,nil) end
  return
 end
 local page=U.GameObject.Find('Canvas/Pages/InLevelMainPage')
 if not page then return end
 local view=page:GetComponent('MonoInLevelMainPage') or
            page:GetComponentInChildren(typeof(M.MonoInLevelMainPage),true)
 if not view then return end
 locks.buttons=locks.buttons or {}
 local bag=readView(view,'bagPageToggle','ASTRALIA_BAG_TOGGLE')
 hide(bag,locks.buttons)
 if bag and not bag:Equals(nil) then hide(bag.targetGraphic,locks.buttons) end
 hide(readView(view,'characterPageToggle','ASTRALIA_CHARACTER_TOGGLE'),locks.buttons)
 hide(readView(view,'characterPageSprite','ASTRALIA_CHARACTER_SPRITE'),locks.buttons)
 if not digit then return end
 locks.actionPanels=locks.actionPanels or {}
 hide(readView(view,'actionPanelContainer','ASTRALIA_ACTION_PANEL'),locks.actionPanels)
end
local function releaseFirst(state)
 if state and state.speed~=nil and not state.object:Equals(nil) then
  state.animator.speed=state.speed
  state.speed=nil
 end
end
local function close(state)
 rawset(_G,key,nil)
 if not state then return end
 releaseFirst(state)
 if state.object:Equals(nil) then
  M.CommonMiscs.DismissExternal(state.handle)
 else
  state.object:SetActive(false)
  M.CommonMiscs.DestroyPrefab(state.handle,state.object,false,true)
 end
end

if message=='battle' then
 local lockOk,lockErr=pcall(setLocks)
 if lockOk then
  pcall(releaseDashBuffer)
 else
  pcall(clearDashBuffer)

 end
end
local function drawCue(digit,page)
 local state=rawget(_G,key)
 if not digit then
  if message=='battle' and state and not state.object:Equals(nil) then
   state.object:SetActive(false)
   return
  end
  close(state)
  return
 end
 page=page or U.GameObject.Find('Canvas/Pages/InLevelMainPage')
 if not page or not page.activeInHierarchy then return end
 if state and (state.object:Equals(nil) or not state.page or not state.page:Equals(page)) then
  close(state)
  state=nil
 end
 if not state then

  if digit==2 then digit=3 end
  local parent=page.transform:Find('GrpMainPage/CountDownTextContainer') or page.transform
  local g,handle=M.CommonMiscs.LoadPrefab('ART/UI/Menus/Widget/InLevel/CountDownText',0)
  assert(g,'')
  state={object=g,handle=handle,page=page}
  rawset(_G,key,state)
  g.transform:SetParent(parent,false)
  g:SetActive(true)
  state.view=assert(g:GetComponentInChildren(typeof(M.MonoCountDown),true),'')
  state.animator=state.view.gameObject:GetComponentInChildren(typeof(U.Animator),true)
  state.labels=state.view.gameObject:GetComponentsInChildren(typeof(U.UI.Text),true)
  state.view:SetCountActive(false)
  state.view:StartReady(false,0,digit)

  if state.animator then state.animator:Update(0) end
 end
 if state.digit==digit then return true end
 if digit==2 and state.frame==U.Time.frameCount then return end
 releaseFirst(state)
 state.view:UpdateReadyText(digit,nil)
 state.digit=digit
 state.frame=U.Time.frameCount

 if digit==3 and state.animator then
  state.animator:Update(0)
  state.speed=state.animator.speed
  state.animator.speed=0
 end
 if digit==1 or digit==3 then
  local g=state.view.gameObject
  local group=g:GetComponent('CanvasGroup')
  if group then
   group.alpha=1
   if digit==1 then group.ignoreParentGroups=true end
  end
  local labels=state.labels
  for i=0,labels.Length-1 do
   local label=labels[i]
   if label.text==tostring(digit) then
    label.color=U.Color.white
    label:CrossFadeAlpha(1,0,true)
    label.canvasRenderer:SetAlpha(1)
   end
  end
 end
 return digit==tonumber(message)
end
local function reportCueError(ok,err)
 if ok then return end
 pcall(function()close(rawget(_G,key))end)

end

local stopKey='__astralia_stygian_stop_arrival'
local function stopArrival()
 local stop=rawget(_G,stopKey)
 rawset(_G,stopKey,nil)
 if stop then stop() end
end
stopArrival()
rawset(_G,refreshKey,nil)
if digit==3 then pcall(close,rawget(_G,key)) end
local ok,done=pcall(drawCue,digit)
if ok and (digit==3 or (digit==2 and not done)) then
 local function refresh(page,visible)
  local old=rawget(_G,key)
  local success,result=pcall(drawCue,digit,page)
  if success and result and visible then releaseFirst(rawget(_G,key)) end
  if not success or result then stopArrival() end
  if not success or (result and digit~=3) then rawset(_G,refreshKey,nil) end
  if success and result and old~=rawget(_G,key) then pcall(setLocks) end
  reportCueError(success,result)
 end
 rawset(_G,refreshKey,refresh)
 if digit==3 and not done then
  local frame
  rawset(_G,stopKey,onRender(function()
   if frame==U.Time.frameCount then return end
   frame=U.Time.frameCount
   refresh()
  end) or false)
 end
else
 reportCueError(ok,done)
end

local lockOk,lockErr=true,nil
if message~='battle' then lockOk,lockErr=pcall(setLocks) end

if digit==1 then
 pcall(armDashBuffer)
end
if preparing or message=='hide' then pcall(clearDashBuffer) end
if message=='finished' then
 local musicOk,musicErr=pcall(function()
  local actor=globalActor or M.BaseActor()
  actor:PlayAudioState('StateGroup_gameState','State_NonCombat')
 end)
 if not musicOk then

 end
end
if not lockOk then

end
