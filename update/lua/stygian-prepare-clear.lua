local U=CS.UnityEngine
local key='__astralia_stygian_boss_containers'
local ok,err=pcall(function()
 local page=U.GameObject.Find('Canvas/Pages/InLevelMainPage')
 if not page then return end
 local current=rawget(_G,key)
 if current and current.page:Equals(page) and current.restore then
  current.reveal=nil
  local valid=false
  for group in pairs(current.groups) do
   if not group:Equals(nil) then group.alpha=0;valid=true end
  end
  if valid then return end
 end
 if current and current.restore then current.restore() end
 local nodes=page:GetComponentsInChildren(typeof(U.Transform),true)
 local groups={}
 for i=0,nodes.Length-1 do
  local node=nodes[i]
  if node.name=='BossHPBar' or node.name=='BossHPBar_Moon' then
   local bar=node.gameObject
   local group=bar:GetComponent('CanvasGroup') or bar:AddComponent(typeof(U.CanvasGroup))
   groups[group]=group.alpha
   group.alpha=0
  end
 end
 local function restore()
  for group,alpha in pairs(groups) do
   if not group:Equals(nil) then group.alpha=alpha end
  end
 end
 rawset(_G,key,{page=page,groups=groups,restore=restore})
end)
