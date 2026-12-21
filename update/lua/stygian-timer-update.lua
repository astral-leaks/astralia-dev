local sample='ASTRALIA_LIGHT_TIMER_VALUES'
if sample=='view' then
 local probe=rawget(_G,'__astralia_stygian_view_probe')
 if probe then probe() end
 return
end
if sample=='ready' then
 local refresh=rawget(_G,'__astralia_stygian_ready_refresh')
 if refresh then refresh() end
 return
end
local prepared=rawget(_G,'__astralia_stygian_boss_containers')
if prepared and prepared.onTimer then prepared.onTimer() end
local state=rawget(_G,'__astralia_stygian_timer')
if state and state.tick then
 state.tick(tonumber(sample))
end
