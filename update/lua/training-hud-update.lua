local state = rawget(_G, '__astralia_training_native_hud')
if state and state.apply then
    state.apply('ASTRALIA_TRAINING_HUD_VALUES', 'ASTRALIA_TRAINING_AVATAR_STATS',
        'ASTRALIA_TRAINING_MEMBER_1', 'ASTRALIA_TRAINING_MEMBER_2', 'ASTRALIA_TRAINING_MEMBER_3',
        'ASTRALIA_TRAINING_MEMBER_4', 'ASTRALIA_TRAINING_MEMBER_5')
end
