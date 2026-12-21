local U=CS.UnityEngine
local M=CS.MoleMole
local values={}
for value in string.gmatch('ASTRALIA_LIGHT_TIMER_VALUES','[^,]+')do values[#values+1]=value end
local seconds=tonumber(values[1])
local timerKey='__astralia_stygian_timer'
local wallEffectKey='__astralia_stygian_wall_effect'
local warm=seconds==-2
local leaving=seconds==-3
local firstBattle=values[2]=='2'
local probeKey='__astralia_stygian_view_probe'
rawset(_G,probeKey,nil)

if leaving then
 local prepared=rawget(_G,'__astralia_stygian_boss_containers')
 if prepared and prepared.restore then pcall(prepared.restore) end
 rawset(_G,'__astralia_stygian_boss_containers',nil)
end

if warm and not rawget(_G,wallEffectKey) then
 pcall(function()
  local effect='ASTRALIA_WALL_EFFECT'
  if not effect:match('^%d+$') then ;return end
  local hash=uint64.parse(effect)
  local loaded,handle=M.CommonMiscs.PreloadPrefab(hash)
  if loaded and handle and handle~=0 then rawset(_G,wallEffectKey,handle) end
 end)
elseif leaving or seconds==-1 then
 local handle=rawget(_G,wallEffectKey)
 if handle then
  rawset(_G,wallEffectKey,nil)
  pcall(function()M.CommonMiscs.DismissExternal(handle)end)
 end
end

local function mount(page)
 local state=rawget(_G,timerKey)
 if state and (not state.object or state.object:Equals(nil) or (page and not state.page:Equals(page))) then
  if state.object and not state.object:Equals(nil) then state.object:SetActive(false) end
  state=nil;rawset(_G,timerKey,nil)
 end
 if seconds==-1 or leaving then
  if state then
   state.object:SetActive(false)
   state.sideLabels,state.total,state.last,state.tick=nil,nil,nil,nil
  end
  if leaving then rawset(_G,timerKey,nil) end
  return
 end
 if not state then
  page=page or U.GameObject.Find('Canvas/Pages/InLevelMainPage')
  local plugin=page and page:GetComponent('MonoPrefabPlugin')
  assert(plugin,'')
  local tr=plugin:GetInstanceAndEnable('DungeonCountDown',false)
  assert(tr,'')
  local g=tr.gameObject
  g.name='astraliaStygianTimer'
  local timer=assert(g:GetComponent('MonoDungeonCountDown'),'')
  timer.valid=true;timer.enabled=false
  local animator=g:GetComponent('Animator');if animator then animator.enabled=false end
  local group=g:GetComponent('CanvasGroup');if group then group.alpha=1 end
  g.transform:SetParent(page.transform,false)
  local rt=g:GetComponent('RectTransform')
  if rt then
   local layout=g:GetComponent('LayoutElement');if layout then layout.ignoreLayout=true end
   rt.anchorMin=U.Vector2(0.5,1);rt.anchorMax=U.Vector2(0.5,1);rt.pivot=U.Vector2(0.5,1)
   rt.anchoredPosition=U.Vector2(0,-142)
  end
  for _,path in ipairs({'Time/Layout/Text_MS','Time/AddTime','Time/Pause','ImgLight','ImgRedLight'})do
   local child=g.transform:Find(path);if child then child.gameObject:SetActive(false) end
  end
  local previous=U.GameObject.Find('astraliaLightBattleTimer')
  if previous then previous:SetActive(false) end
  state={object=g,timer=timer,page=page}
  rawset(_G,timerKey,state)
 end
 if warm then
  state.object:SetActive(false)
 else
  if not state.object.activeSelf then state.object:SetActive(true) end
 end
end

local function startClock(state)
  state.total=seconds;state.sideLabels=nil;state.last=nil
  local function tick(seconds)
   if state.last==seconds then return end
   if state.object and not state.object:Equals(nil) and state.timer then
    state.timer:SetCountdownText(seconds)
   end
   state.last=seconds
   if not state.total or seconds==state.total then return end
   local pattern='%d+(%s*/%s*'..state.total..')%f[^%d]'
   if not state.sideLabels or (not next(state.sideLabels) and seconds<=state.retrySide) then
    state.sideLabels={}
    state.retrySide=seconds-2

    local sides=U.Object.FindObjectsOfType(typeof(M.MonoInLevelGalleySide))
    for i=0,sides.Length-1 do
     local labels=sides[i]:GetComponentsInChildren(typeof(U.UI.Text),false)
     for j=0,labels.Length-1 do
      local label=labels[j]
      if (label.text or ''):find(pattern) then state.sideLabels[label]=true end
     end
    end
   end
   for label in pairs(state.sideLabels) do
    if label:Equals(nil) or not label.gameObject.activeInHierarchy or not (label.text or ''):find(pattern) then
     state.sideLabels[label]=nil
    else
     local nextValue=label.text:gsub(pattern,tostring(math.max(0,state.total-seconds))..'%1',1)
     if label.text~=nextValue then label.text=nextValue end
    end
   end
  end
  state.tick=function(sample)
   local ok,err=pcall(tick,sample)
   if not ok and not state.issue then state.issue=true; end
  end
  state.tick(seconds)
end

if not warm then
 local page=firstBattle and U.GameObject.Find('Canvas/Pages/InLevelMainPage') or nil
 local ok,err=pcall(mount,page)
 if firstBattle then

  local state=rawget(_G,timerKey) or {}
  rawset(_G,timerKey,state)
  startClock(state)
 end
 return
end

local ticket=values[3]
local previous,frame,lastOpacity,mainFrame
local function covered()
 local loading=U.Object.FindObjectOfType(typeof(M.MonoLoadingCanvas))
 if not loading or not loading.gameObject.activeInHierarchy then return false end
 local root=loading.gameObject
 if root.GetComponent then
  local canvas=root:GetComponent('Canvas')
  if canvas and not canvas.enabled then return false end
  local group=root:GetComponent('CanvasGroup')
  if group then
   local opacity=group.alpha
   local fading=lastOpacity and opacity<lastOpacity
   lastOpacity=opacity
   if opacity<=0 or fading then return false end
  end
 end
 return true
end
local function probe()
 local page=U.GameObject.Find('Canvas/Pages/InLevelMainPage')
 if not page or not page.activeInHierarchy then previous=nil;lastOpacity=nil;mainFrame=nil;return end
 if ticket then

  if not previous or not previous:Equals(page) then
   previous=page;frame=U.Time.frameCount;lastOpacity=nil;mainFrame=nil
  end
  local ok,hidden=pcall(covered)

  local refresh=rawget(_G,'__astralia_stygian_ready_refresh')

  if ok and hidden and refresh and M.ActorUtils.IsInMainPage then
   local checked,main=pcall(M.ActorUtils.IsInMainPage)
   if checked and main and rawget(_G,'__astralia_stygian_ready') then
    mainFrame=mainFrame or U.Time.frameCount
    if U.Time.frameCount>mainFrame then hidden=false end
   else mainFrame=nil end
  end
  if refresh then refresh(page,not (ok and hidden)) end
  if (ok and hidden) or frame==U.Time.frameCount then return end
 end
 rawset(_G,probeKey,nil)
 pcall(mount,page)
 if ticket then
  M.ActorUtils.VeryImportantError('ASTRALIA stygian view '..ticket,1,0,'',false,0,0,'')
 end
end
if ticket then rawset(_G,probeKey,probe) end
probe()
