local ok,err=pcall(function()
 local manager=CS.MoleMole.BaseActor().actMgr
 assert(manager~=nil,'')
 local count=0
 for token in string.gmatch('ASTRALIA_NPC_IDS','%d+') do
  local alias='astraliaNpc_'..token
  local actor=manager:GetActor(alias)
  if actor~=nil then actor:Destroy(false);count=count+1 end
 end

end)
