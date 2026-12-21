local state = rawget(_G, '__astralia_training_native_hud')
if state and state.enabled and not state.active and state.refresh then state.refresh() end
