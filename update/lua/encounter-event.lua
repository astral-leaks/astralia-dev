local key,owner,value,gadget=string.match('ASTRALIA_ENCOUNTER_EVENT','^(%a+):(%d+):(%d+):?(%d*)$')
local state=rawget(_G,'__astralia_native_boss_combat')
if not key or not owner or not value then return end
if state and state.entity and state.entity~=owner then return end
if (key=='hp' or key=='shield' or key=='refresh' or key=='nail') and state and state.entity==owner and state.quest then
 if key=='hp' then state.ratio=math.min(1,tonumber(value)/10000) end
 if key=='shield' then state.charge=math.min(1,tonumber(value)/10000) end
 if key=='nail' then
  if gadget=='' then return end
  if value=='0' then
   if state.nailOwner~=gadget then return end
   state.nail,state.nailOwner=nil,nil
  else
   state.nailOwner=gadget
   state.nail=math.min(1,tonumber(value)/10000)
  end
 end

 if key=='refresh' then
  if state.charge==nil then state.charge=0 end
  if state.refresh then state.refresh() end
 end
 state.nextCheck=nil
 state.render()
elseif key=='line' then
 local ok,err=pcall(function() CS.MoleMole.ActorUtils.ShowReminder(tonumber(value)) end)
end
