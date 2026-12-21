local U=CS.UnityEngine
local M=CS.MoleMole
local key='__astralia_stygian_boss_containers'
local dispatchKey='__astralia_stygian_boss_dispatch'
local prepared=rawget(_G,key)
if not prepared or prepared.reveal then return end
local function release()
 if rawget(_G,key)==prepared then rawset(_G,key,nil) end
 prepared.reveal=nil
 prepared.restore()
end
local function reveal()
 if prepared.page:Equals(nil) or not next(prepared.groups) then release();return end
 local now=U.Time.unscaledTime
 if prepared.nextCheck and now<prepared.nextCheck then return end
 prepared.nextCheck=now+0.1
 for group in pairs(prepared.groups) do
  if group:Equals(nil) then prepared.groups[group]=nil
  elseif group.gameObject.activeInHierarchy then
   local bars=group.gameObject:GetComponentsInChildren(typeof(M.MonoCombatBars),false)
   for i=0,bars.Length-1 do
    local label=bars[i].combatName
    local name=label and label.text
    if name and name~='' and name~='BOSS NAME' and label.gameObject.activeInHierarchy then
     release()
     return
    end
   end
  end
 end
end
prepared.reveal=reveal
local function dispatch()
 local current=rawget(_G,key)
 if not current or not current.reveal then return end
 local ok,problem=pcall(current.reveal)
 if not ok then
  rawset(_G,key,nil)
  pcall(current.restore)

 end
end
dispatch()
if prepared.reveal and not rawget(_G,dispatchKey) then
 local ok=pcall(function()U.Canvas.add_willRenderCanvases(dispatch)end)
 if not ok then ok=pcall(function()U.Canvas.willRenderCanvases('+',dispatch)end) end

 if ok then rawset(_G,dispatchKey,dispatch) else prepared.onTimer=dispatch end
end
