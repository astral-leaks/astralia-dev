local U, M = CS.UnityEngine, CS.MoleMole
local mixedTitle = 'ASTRALIA_MIXED_WISH_TITLE'
local mixedPrefab, titleProperty = 'ASTRALIA_MIXED_PREFAB','ASTRALIA_WISH_TITLE_PROPERTY'
local mixedBackground, mixedPreview = 'ASTRALIA_MIXED_BACKGROUND','ASTRALIA_MIXED_PREVIEW'
local hasMixed = not mixedTitle:match('^ASTRALIA_') and mixedTitle ~= ''
local SPRITE_LOADER = 'ASTRALIA_SPRITE_LOAD_METHOD'
local styleOwner,styleGetter = 'ASTRALIA_WISH_STYLE_OWNER','ASTRALIA_WISH_STYLE_GETTER'
local elementType,applyElement = 'ASTRALIA_WISH_ELEMENT_ENUM','ASTRALIA_WISH_APPLY_ELEMENT'
local colorField,iconField = 'ASTRALIA_WISH_ELEMENT_COLOR','ASTRALIA_WISH_ICON_HASH'
local slotField,imageField = 'ASTRALIA_WISH_SLOTS','ASTRALIA_WISH_ELEMENT_IMAGE'
local assetType,styleMembers = 'ASTRALIA_WISH_ASSET_TYPE','ASTRALIA_WISH_STYLE_MEMBERS'
local prefabOwner,prefabLoad = 'ASTRALIA_WISH_PREFAB_OWNER','ASTRALIA_WISH_PREFAB_LOAD'
local prefabDestroy,prefabDismiss = 'ASTRALIA_WISH_PREFAB_DESTROY','ASTRALIA_WISH_PREFAB_DISMISS'
local framePath,frameChoices = 'ASTRALIA_WISH_FRAME_PATH','ASTRALIA_WISH_FRAME_CHOICES'
local panelProperty,gridProperty = 'ASTRALIA_WISH_PANEL_ROOT','ASTRALIA_WISH_TAB_GRID'
local panelGetter,gridGetter = 'ASTRALIA_WISH_PANEL_GETTER','ASTRALIA_WISH_GRID_GETTER'
if not hasMixed and (SPRITE_LOADER == '' or SPRITE_LOADER:match('^ASTRALIA_')) then return '' end

local rawPickups = table.concat({
    'ASTRALIA_WISH_ELEMENT_PICKUPS_0','ASTRALIA_WISH_ELEMENT_PICKUPS_1',
    'ASTRALIA_WISH_ELEMENT_PICKUPS_2','ASTRALIA_WISH_ELEMENT_PICKUPS_3',
    'ASTRALIA_WISH_ELEMENT_PICKUPS_4','ASTRALIA_WISH_ELEMENT_PICKUPS_5',
    'ASTRALIA_WISH_ELEMENT_PICKUPS_6','ASTRALIA_WISH_ELEMENT_PICKUPS_7'
})
local key = 'AstraliaWishArt'
local binding = table.concat({rawPickups,SPRITE_LOADER,mixedTitle,mixedPrefab,mixedBackground,mixedPreview,
    titleProperty,styleOwner,styleGetter,elementType,applyElement,colorField,iconField,slotField,imageField,
    assetType,styleMembers,panelProperty,gridProperty,panelGetter,gridGetter,
    prefabOwner,prefabLoad,prefabDestroy,prefabDismiss,framePath,frameChoices},'\n')

local function install()
local artwork,previewIds={},{}

local ownerKey=key..'Owner'
local owner=rawget(_G,ownerKey)
local pollDelay=0.5
if owner and owner.poll==rawget(_G,key) and owner.binding==binding and owner.last then
    local elapsed=U.Time.realtimeSinceStartup-owner.last
    if elapsed>=0 and elapsed<=2*pollDelay then

        if owner.refresh then owner.refresh(true) end
        return ''
    end
end
if owner and owner.release then owner.release() end
owner={binding=binding}
if rawPickups:find('|', 1, true) then
    for entry in string.gmatch(rawPickups, '[^;]+') do
        local id, sprite, hash, zoom, x, y, r, g, b =
            entry:match('^([^|]+)|([^|]+)|([^|]+)|([^|]*)|([^|]*)|([^|]*)|?([^|]*)|?([^|]*)|?([^|]*)$')
        if id and sprite and hash and id ~= '' and sprite ~= '' and hash ~= '' then
            local layout = nil
            if sprite:sub(1,1)~='@' and zoom ~= '' and x ~= '' and y ~= '' then
                layout = { zoom = tonumber(zoom), x = tonumber(x), y = tonumber(y) }
            end
            local accent = nil
            if sprite:sub(1,1)~='@' and r ~= '' and g ~= '' and b ~= '' then
                accent = { r = tonumber(r), g = tonumber(g), b = tonumber(b) }
            end
            local current = { sprite = sprite, hash = hash, layout = layout, accent = accent }
            if sprite == '@avatar' then
                current.tab = zoom
                current.element = x
            end
            if sprite:sub(1,1)=='@' then current.supportCount=tonumber(r) end
            local preview = y ~= '' and sprite:sub(1,1)=='@' and y or ('UI_Tab_GachaShowPanel_'..id)
            if previewIds[preview] and previewIds[preview]~=id then
                error('',0)
            end
            previewIds[preview] = id
            if artwork[id] then
                local group = artwork[id]
                group.second = current
                group.items[#group.items + 1] = current
            else
                artwork[id] = current
                current.items = {current}
            end
        end
    end
end

local function visitTree(root, visit)
    if visit(root) then return end
    for index = 0, root.childCount - 1 do
        visitTree(root:GetChild(index), visit)
    end
end

local uiTypes = {}
local function tryGet(f)
    local ok,value=pcall(f)
    if ok then return value end
end
local function uiType(name)
    if uiTypes[name] then return uiTypes[name] end
    local full='UnityEngine.UI.'..name
    local kind=tryGet(function() return typeof(U.UI[name]) end)
        or tryGet(function() return CS.System.Type.GetType(full..', UnityEngine.UI') end)
        or tryGet(function() return uiTypes.Image.Assembly:GetType(full) end)
    if kind then uiTypes[name]=kind end
    return kind
end

local function imageComponents(root,includeInactive)
    local kind=uiType('Image')
    if kind then
        local result=tryGet(function() return root.gameObject:GetComponentsInChildren(kind,includeInactive or false) end)
        if result then return result end
    end

    local found={Length=0}
    visitTree(root,function(node)
        local go=node.gameObject
        if not includeInactive and go.activeInHierarchy==false then return true end
        local image=tryGet(function() return go:GetComponent('Image') end)
        if image then
            found[found.Length]=image
            found.Length=found.Length+1
            if not uiTypes.Image then
                local actual=tryGet(function() return image:GetType() end)
                while actual and actual.FullName~='UnityEngine.UI.Image' do
                    actual=tryGet(function() return actual.BaseType end)
                end
                if actual then uiTypes.Image=actual end
            end
        end
    end)
    if found.Length==0 and not kind then error('',0) end
    return found
end

local function visitSpriteImages(root, visit, includeEmpty, includeInactive)
    local components = imageComponents(root,includeInactive)
    for index = 0, components.Length - 1 do
        local image = components[index]
        if image then
            local sprite = image.overrideSprite or image.sprite
            if sprite or includeEmpty then visit(image, sprite) end
        end
    end
end

local loaded = {}
local function loadSprite(page, hash)
    if loaded[hash] then return loaded[hash] end
    local fn = page[SPRITE_LOADER]
    if not fn then error('',0) end

    local sprite = fn(page, type(hash)=='string' and uint64.parse(hash) or hash)
    if sprite then loaded[hash]=sprite end
    return sprite
end

local artSlots,hidden,groups = {},{},{}
local function bindImage(image,sprite)
    local saved=artSlots[image]
    if not saved then
        saved={aspect=image.preserveAspect}
        artSlots[image]=saved
    end
    local source,override=image.sprite,image.overrideSprite
    if not saved.art or source~=saved.art then
        saved.source=source
        saved.override=nil
    end
    if override~=saved.art and override~=source then saved.override=override end
    saved.art=sprite
    if not image.preserveAspect then image.preserveAspect=true end
    if source~=sprite then image.sprite=sprite end
    if image.overrideSprite~=sprite then image.overrideSprite=sprite end
end
local function hideOriginal(image)
    if hidden[image]==nil then hidden[image]=image.enabled end
    if image.enabled then image.enabled=false end
end
local function swap(page, image, previous, avatar, layout)
    if avatar.sprite == '*' or avatar.sprite:sub(1,1) == '@' then
        local sprite = loadSprite(page, avatar.hash)
        if not sprite then error('',0) end
        bindImage(image,sprite)
        return
    end
    local changed = tostring(previous.name) ~= avatar.sprite
    if not changed and not layout then return end
    local sprite = changed and loadSprite(page, avatar.hash) or previous
    if not sprite or tostring(sprite.name) ~= avatar.sprite then
        error('',0)
    end
    local rect = image.rectTransform
    local parent = rect.parent.rect
    local center = U.Vector2(0.5, 0.5)
    rect.anchorMin = center
    rect.anchorMax = center
    rect.pivot = center
    local zoom = layout and layout.zoom or 1
    rect.anchoredPosition = U.Vector2(layout and parent.width * layout.x or 0,
        layout and parent.height * layout.y or 0)
    rect.sizeDelta = U.Vector2(parent.width * zoom, parent.height * zoom)
    image.preserveAspect = true
    if changed then
        image.sprite = sprite
        if image.overrideSprite ~= sprite then image.overrideSprite = sprite end
    end
end

local function clientType(path)
    assert(path~='' and not path:match('^ASTRALIA_'),'')
    local current=CS
    for part in path:gmatch('[^.]+') do current=current[part] end
    return current
end

local styles, panelStates, badges = {}, {}, {}

local function assetStyle(token)
    local member
    for name in styleMembers:gmatch('[^,]+') do
        if name:lower()==token:lower() then
            assert(not member,'')
            member=name
        end
    end
    assert(member,'')
    local kind=assert(typeof(clientType(assetType)),'')
    local assets=U.Resources.FindObjectsOfTypeAll(kind)
    assert(assets and assets.Length==1,'')
    return assets[0][member]
end
local function elementStyle(token)
    local entry=styles[token] or {}
    styles[token]=entry
    if entry.retryAt and U.Time.realtimeSinceStartup<entry.retryAt then return entry end
    if not entry.value then
        local ok,value=pcall(function() return clientType(elementType)[token] end)
        if not ok or value==nil then

        else entry.value=value end
    end
    if not entry.color then
        local ok,err=pcall(function()
            local found,style=pcall(function()
                assert(entry.value,'')
                local provider=clientType(styleOwner)
                return assert(provider[styleGetter](entry.value),'')
            end)
            if not found then

                style=assetStyle(token)
            end
            local c=assert(style[colorField],'')
            assert(c.r and c.g and c.b and math.max(c.r,c.g,c.b)>0,'')
            entry.color={r=c.r,g=c.g,b=c.b}
            entry.hash=style[iconField]
            if not entry.hash or tostring(entry.hash)=='0' then
                entry.hash=nil

            end
        end)
    end
    if not entry.color or not entry.value then
        entry.retryDelay=math.min((entry.retryDelay or pollDelay)*2,5)
        entry.retryAt=U.Time.realtimeSinceStartup+entry.retryDelay
    else entry.retryAt=nil end
    return entry
end

local function panelStyle(page,root,token,style)
    if not style.value and not style.hash then return false end
    local state=panelStates[root]
    if not state or state.token~=token or (not state.panel and U.Time.realtimeSinceStartup>=state.retryAt) then
        local kind=tryGet(function() return typeof(M.MonoGachaPanel) end)
        local panel=tryGet(function() return root.gameObject:GetComponent(kind or 'MonoGachaPanel') end)
        if not panel and kind then
            panel=tryGet(function() return root.gameObject:GetComponentInChildren(kind) end)
        end
        state={token=token,panel=panel,retryAt=U.Time.realtimeSinceStartup+pollDelay}
        panelStates[root]=state
    end
    local panel=state.panel
    if not panel then

        return false
    end
    if style.value and not state.applied then
        local ok,err=pcall(function() return panel[applyElement](panel,style.value) end)
        if ok and err~=false then state.applied=true
        else  end
    end

    if style.hash then
        local ok,err=pcall(function()
            if not state.badge then
                local slots=assert(panel[slotField],'')
                assert(slots.Length==1,'')
                state.badge=assert(slots[0][imageField],'')
            end
            local image=state.badge
            local sprite=assert(loadSprite(page,style.hash),'')
            if image.overrideSprite~=sprite then
                local original=image.overrideSprite
                if original==image.sprite then original=nil end
                local saved=badges[image] or {}
                if image.overrideSprite~=saved.applied then saved.original=original end
                saved.applied=sprite
                badges[image]=saved
                image.overrideSprite=sprite
            end
        end)
    end
    return state.applied
end

local function graphicRect(image)
    return image.rectTransform or tryGet(function() return image.gameObject:GetComponent('RectTransform') end)
        or image.transform
end

local function layer(parent, name)
    local old = parent:Find(name)
    local kind=uiType('Image')
    if old and kind then
        local existing=tryGet(function() return old.gameObject:GetComponent(kind) end)
        if existing then return existing end
        error('',0)
    end
    if not kind then error('',0) end
    local obj=assert(U.GameObject(name),'')
    local ok,result=pcall(function()
        local image=assert(obj:AddComponent(kind),'')
        local rect=assert(graphicRect(image),'')
        rect:SetParent(parent,false)
        image.raycastTarget=false
        return image
    end)
    if not ok then U.Object.Destroy(obj); error('',0) end
    return result
end

local function splitImages(image,prefix,sprites)
    local root=assert(graphicRect(image),'')
    local icons={}
    local ok,err=pcall(function()
        for i,sprite in ipairs(sprites) do
            local icon=layer(root,prefix..i)
            icons[i]=icon
            local t=assert(graphicRect(icon),'')
            t.anchorMin=U.Vector2((i-1)/#sprites,0)
            t.anchorMax=U.Vector2(i/#sprites,1)
            t.offsetMin,t.offsetMax=U.Vector2(0,0),U.Vector2(0,0)
            icon.sprite,icon.preserveAspect=sprite,true
            icon.gameObject:SetActive(true)
        end
    end)
    if not ok then
        for _,icon in ipairs(icons) do icon.gameObject:SetActive(false) end
        error('',0)
    end
    return icons
end

local function spriteRegion(sprite)
    local ok,rect=pcall(function() return sprite.textureRect end)
    if ok and rect and rect.width>0 and rect.height>0 then return rect end

    local uv=sprite.uv
    if not uv or uv.Length==0 then error('',0) end
    local left,bottom,right,top=1,1,0,0
    for i=0,uv.Length-1 do
        left,bottom=math.min(left,uv[i].x),math.min(bottom,uv[i].y)
        right,top=math.max(right,uv[i].x),math.max(top,uv[i].y)
    end
    local t=sprite.texture
    return U.Rect(left*t.width,bottom*t.height,(right-left)*t.width,(top-bottom)*t.height)
end
local tabs = {}

local readback = tryGet(function()
    return type(U.RenderTexture.GetTemporary)=='function' and type(U.Graphics.Blit)=='function'
        and type(U.Sprite.Create)=='function' and U.TextureFormat.RGBA32~=nil
end)

local function portrait(sprite, image)
    local rect=tryGet(function() return graphicRect(image).rect end)
    if not rect or rect.width<=0 or rect.height<=0 then return sprite end
    if not tryGet(function() return type(U.Sprite.Create)=='function' and sprite.texture end) then
        return sprite
    end
    local ok,crop=pcall(function()
        local r=spriteRegion(sprite)
        local h=r.width*rect.height/rect.width
        if h>=r.height then return sprite end
        local y=r.y+(r.height-h)/2+math.min((r.height-h)/2,r.height/6)
        return assert(U.Sprite.Create(sprite.texture,U.Rect(r.x,y,r.width,h),U.Vector2(.5,.5)),
            '')
    end)
    if ok then return crop end

    return sprite
end
local function releaseTab(image,saved)
    tabs[image]=nil
    if saved.direct then
        local ownOverride=image.overrideSprite==saved.art
        if image.sprite==saved.art then image.sprite=saved.source end
        if ownOverride then image.overrideSprite=image.sprite==saved.source and saved.originalOverride or nil end
        image.preserveAspect=saved.aspect

        if saved.crop then U.Object.Destroy(saved.crop) end
    else
        for _,icon in ipairs(saved.icons) do icon.gameObject:SetActive(false) end
        image.enabled=saved.enabled
    end
end

local function inTab(page,image)
    local kind=tryGet(function() return typeof(M.MonoGachaTab) end)
    if kind and tryGet(function() return image.gameObject:GetComponentInParent(kind) end) then return true end
    return tryGet(function() return image.transform:IsChildOf(page[gridProperty].transform) end)
end

local retries = {}
local function sample(key, read)
    local now = U.Time.realtimeSinceStartup
    local previous = retries[key]
    if previous and now < previous.at then return nil end
    local ok, result = pcall(read)
    if ok and result then retries[key] = nil; return result end
    local delay = previous and previous.delay * 2 or 0.5
    retries[key] = {at=now+delay, delay=delay}

end
local function updateTab(page, image, group)
    local saved=tabs[image]
    if saved and saved.group~=group then releaseTab(image,saved); saved=nil end
    if not saved then
        local original=image.overrideSprite
        if original==image.sprite then original=nil end
        local sprites={}
        for i,item in ipairs(group.items) do
            local hash=item.tab or item.hash
            sprites[i]=assert(loadSprite(page,hash),'')
        end
        saved={group=group,source=image.sprite,originalOverride=original}
        if #sprites==1 then
            saved.direct=true
            saved.aspect=image.preserveAspect
            saved.art=group.sprite=='@avatar' and portrait(sprites[1],image) or sprites[1]
            if saved.art~=sprites[1] then saved.crop=saved.art end
        else

            saved.enabled=image.enabled
            saved.icons=splitImages(image,'AstraliaTab',sprites)
        end
        tabs[image]=saved
    end
    if saved.direct then
        if not image.preserveAspect then image.preserveAspect=true end
        if image.sprite~=saved.art then image.sprite=saved.art end
        if image.overrideSprite~=saved.art then image.overrideSprite=saved.art end
    else
        local tint=image.canvasRenderer and tryGet(function() return image.canvasRenderer:GetColor() end)
        local c=image.color
        if c~=saved.color or tint~=saved.tint then
            for _,icon in ipairs(saved.icons) do
                if c then icon.color=c end
                if tint and icon.canvasRenderer then icon.canvasRenderer:SetColor(tint) end
            end
            saved.color,saved.tint=c,tint
        end
        if image.enabled~=false then image.enabled=false end
    end
end

local masks, maskedImages, tints, pendingMasks = {}, {}, {}, {}
local function frameMask(sprite,accent,key)
    local source = sprite.texture
    local region = spriteRegion(sprite)

    local scale = math.min(1,192/math.max(region.width,region.height))
    local w,h = math.max(1,math.ceil(region.width*scale)),math.max(1,math.ceil(region.height*scale))
    local tex = U.Texture2D(w,h,U.TextureFormat.RGBA32,false)
    local rt,old
    local ok,err = pcall(function()
        if readback then
            old = U.RenderTexture.active
            rt = U.RenderTexture.GetTemporary(w,h,0)
            U.Graphics.Blit(source,rt,U.Vector2(region.width/source.width,region.height/source.height),
                U.Vector2(region.x/source.width,region.y/source.height))
            U.RenderTexture.active = rt
            tex:ReadPixels(U.Rect(0,0,w,h),0,0)
        end
    end)
    if rt then
        U.RenderTexture.active = old
        U.RenderTexture.ReleaseTemporary(rt)
    end
    if not ok then U.Object.Destroy(tex); error('',0) end

    local pixels,first=nil,0
    local function step()
        pixels=pixels or tex:GetPixels()
        local lo = math.min(accent.r,accent.g,accent.b)
        local hi = math.max(accent.r,accent.g,accent.b)
        local limit=math.min(first+512,pixels.Length)
        for i=first,limit-1 do
            local p
            if readback then p=pixels[i]
            else
                local u=(region.x+((i%w)+0.5)*region.width/w)/source.width
                local v=(region.y+(math.floor(i/w)+0.5)*region.height/h)/source.height
                p=source:GetPixelBilinear(u,v)
            end
            local v = math.max(p.r,p.g,p.b)
            local chroma = v-math.min(p.r,p.g,p.b)

            if chroma > 0 and p.a > 0 then
                local k=chroma/math.max(hi-lo,chroma/v)
                pixels[i] = U.Color(v-k*(hi-accent.r),v-k*(hi-accent.g),v-k*(hi-accent.b),p.a)
            elseif not readback then pixels[i]=p end
        end
        first=limit
        if first<pixels.Length then return end
        tex:SetPixels(pixels)
        tex:Apply(false,true)
        return assert(U.Sprite.Create(tex,U.Rect(0,0,w,h),U.Vector2(0.5,0.5)),'')
    end
    local prepared,result=pcall(step)
    if not prepared then U.Object.Destroy(tex); error('',0) end
    if result then return result end
    pendingMasks[key]={tex=tex,step=step}
    return true
end
local function advanceMask()
    local key,work=next(pendingMasks)
    if not key then return end
    local ok,result=pcall(work.step)
    if ok and not result then return end
    pendingMasks[key]=nil
    if ok then masks[key]=result
    else
        U.Object.Destroy(work.tex)
        sample(key,function() error('',0) end)
    end
end

local function tintFrame(image,accent)
    if not image or not accent then return end
    local c=image.color
    if not c then error('',0) end
    if c.r==accent.r and c.g==accent.g and c.b==accent.b then return end
    local saved=tints[image]
    local original=c
    if saved and c.r==saved.applied.r and c.g==saved.applied.g and c.b==saved.applied.b then
        original=saved.original
    end
    tints[image]={original=original,applied=accent}
    image.color=U.Color(accent.r,accent.g,accent.b,c.a)
end

local function frameKey(sprite)
    if not sprite then return end
    local name=tostring(sprite.name):lower()
    local family,suffix=name:match('^(ui_gachashowpanel_bg_)(%a+)$')
    if not family then return end
    local match
    for member in styleMembers:lower():gmatch('[^,]+') do
        if member==suffix then return family,member end
        if member:sub(1,#suffix)==suffix then
            if match then match=false elseif match==nil then match=member end
        end
    end
    return family,match
end
local function ribbonRole(image)
    local node=tostring(image.gameObject.name):lower()
    local owner=image.transform and image.transform.parent
    local parent=owner and tostring(owner.name):lower()
    if node=='imgbg' and parent=='tag' then return 'tag' end
    if node=='name' and parent=='content' and owner.parent and
       tostring(owner.parent.name):lower()=='scrollview' then return 'guarantee' end
end

local donors,attempted,frameOverrides,loadedFrames={}, {}, {}, {}
local candidates={}
for token,list in frameChoices:gmatch('([%a*]+)=([%w,]+)') do
    local ids={}
    for id in list:gmatch('[%w]+') do ids[#ids+1]=id end
    candidates[token:lower()]=ids
end
local function releaseDonor(d)
    local ok,err=pcall(function()
        if d.object and not tryGet(function() return d.object:Equals(nil) end) then
            d.api[prefabDestroy](d.handle,d.object,false,true)
        elseif d.handle and d.handle~=0 then
            d.api[prefabDismiss](d.handle,true)
        end
    end)
end
local function inspectDonor(d)
    assert(d.object,'')
    d.object:SetActive(false)
    local colors={}
    visitSpriteImages(d.object.transform,function(image,sprite)
        local family,token=frameKey(sprite)
        if family then
            assert(token,'')
            assert(not d.sprite or d.sprite==sprite,'')
            d.sprite,d.key=sprite,family..token
        end
        local role=ribbonRole(image)
        if role then
            local c=image.color
            local old=colors[role]
            assert(not old or (old.r==c.r and old.g==c.g and old.b==c.b),'')
            colors[role]={r=c.r,g=c.g,b=c.b}
        end
    end,true,true)
    assert(d.sprite,'')
    d.colors=colors
end
local function borrowFrame(family,token)
    local key=family..token
    if donors[key] then return donors[key] end
    local queue=candidates[token] or {}
    if #queue==0 and not candidates['*'] then return nil,'' end
    local api=clientType(prefabOwner)
    if type(api[prefabLoad])~='function' or type(api[prefabDestroy])~='function'
        or type(api[prefabDismiss])~='function' then return nil,'' end

    for _,ids in ipairs({queue,candidates['*']}) do
        for _,id in ipairs(ids) do
            if not attempted[id] then
                attempted[id]=true
                local d={api=api,id=id}
                local ok,err=pcall(function()
                    d.object,d.handle=api[prefabLoad](framePath..id,0)
                    inspectDonor(d)
                end)
                if not ok then
                    releaseDonor(d)
                    return nil,''
                end
                if d.key==key then
                    donors[key]=d
                    return d
                end
                local name=tostring(d.sprite.name)
                releaseDonor(d)
                return nil,''
            end
        end
    end
    return nil,''
end

local function loadedFrame(source,family,token)
    local key=family..token
    if loadedFrames[key]==nil then
        loadedFrames[key]=tryGet(function()
            local sprites=U.Resources.FindObjectsOfTypeAll(source:GetType())
            local candidate
            for i=0,sprites.Length-1 do
                local s=sprites[i]
                local f,element=frameKey(s)
                if f==family and element==token then
                    if candidate and candidate~=s then return nil end
                    candidate=s
                end
            end
            return candidate
        end) or false
    end
    return loadedFrames[key]
end
local function restoreTint(image,tint)
    local c,applied,original=image.color,tint.applied,tint.original
    if c.r==applied.r and c.g==applied.g and c.b==applied.b then
        image.color=U.Color(original.r,original.g,original.b,c.a)
    end
end
local function applyNativeFrame(cache,token,id)
    local image=cache.frame
    local source=image.sprite
    local family,current=frameKey(source)
    local wanted=token:lower()
    if not current then

        return
    end
    local prior=frameOverrides[image]
    if current==wanted then
        if prior and image.overrideSprite==prior.applied then image.overrideSprite=prior.original end
        frameOverrides[image]=nil
        for _,label in ipairs(cache.labels) do
            if tints[label] then restoreTint(label,tints[label]);tints[label]=nil end
        end
        return
    end
    local ok,donor,reason=pcall(borrowFrame,family,wanted)
    if not ok then reason,donor=tostring(donor),nil end
    if not donor then
        local sprite=loadedFrame(source,family,wanted)
        if not sprite then

            return
        end

        donor={sprite=sprite}
    end
    local override=image.overrideSprite
    if not prior or override~=prior.applied then
        if override==source then override=nil end
        prior={original=override}
        frameOverrides[image]=prior
    end
    if image.overrideSprite~=donor.sprite then image.overrideSprite=donor.sprite end
    prior.applied=donor.sprite
    if not donor.colors then return end
    if #cache.labels==0 then  end
    for _,image in ipairs(cache.labels) do
        local role=ribbonRole(image)
        local color=donor.colors[role]
        if color then tintFrame(image,color)
        else  end
    end
end

local function ink(accent,labels)
    if not accent then return end
    for _,image in ipairs(labels) do
        local base=tints[image] and tints[image].original or image.color
        if base then
            local ceiling=math.max(base.r,base.g,base.b)
            local peak=math.max(accent.r,accent.g,accent.b)
            if ceiling>0 and ceiling<peak then
                local function channel(c,b)
                    return c*(ceiling/peak)*(ceiling+(1-ceiling)*b/ceiling)
                end
                return {r=channel(accent.r,base.r),g=channel(accent.g,base.g),b=channel(accent.b,base.b)}
            end
        end
    end
    return accent
end
local function applyFrameAccent(background, accent)
    if not accent then return false end
    if not background then return false end

    local color=background.color
    local tinted=color and (color.r~=color.g or color.g~=color.b)
    local node=tostring(background.gameObject.name):lower()
    if tinted or node:find('frame',1,true) or node:find('bgright',1,true) then
        tintFrame(background,accent)
        return true
    end
    local source = background.sprite
    if not source or not source.texture then return false end
    if not readback and not tryGet(function()
        return source.texture.isReadable and type(source.texture.GetPixelBilinear)=='function'
            and U.Texture2D and U.Sprite.Create
    end) then
        return false
    end
    local key = table.concat({source:GetInstanceID(),accent.r,accent.g,accent.b},'/')
    if pendingMasks[key] then return true end
    if not masks[key] then
        local result=sample(key,function() return frameMask(source,accent,key) end)
        if pendingMasks[key] then return true end
        masks[key]=result
    end
    if not masks[key] then return false end
    if background.overrideSprite~=masks[key] then background.overrideSprite = masks[key] end
    maskedImages[background]=masks[key]
    return true
end

local function weaponSlots(root,id,n,supportCount)
    local slots,art,names = {},{},{}
    local featured,support,seen={}, {}, {}
    local count,duplicate=0,false
    visitSpriteImages(root,function(image,sprite)
        local name = tostring(image.gameObject.name)
        if name:match('^Astralia') then return end
        local source = sprite and tostring((image.sprite or sprite).name) or ''
        local key = name:lower():gsub('[^%w]','')

        local row,position=key:match('^up(%d+)image(%d+)$')
        if row then
            if tonumber(row)==1 then
                local i=tonumber(position)
                if seen[i] then duplicate=true end
                seen[i]=image
                featured[#featured+1]=i
            else
                support[#support+1]=image
            end
            return
        end
        local index = key:match('^up(%d+)image$') or key:match('^weapon(%d+)image$')
            or key:match('^imgweapon(%d+)$') or key:match('^up(%d+)$')
        if index then
            index=tonumber(index)
            if slots[index] then duplicate=true end
            slots[index]=image
            count=count+1
        end
        local weapon = source:find('^UI_Gacha_Equip') or source:find('^UI_EquipIcon_')
        local panelArt = source:find('^UI_GachaShowPanel_') and source:lower():find('up')
        if weapon or panelArt then
            art[#art+1] = image
        end
        if #names<16 then names[#names+1] = name end
    end,true,true)
    if #featured>0 then
        if count>0 then duplicate=true end
        table.sort(featured)
        for i,index in ipairs(featured) do slots[i]=seen[index] end
        count=#featured
    end
    if count==0 and (#art==1 or #art==n) then slots,count=art,#art end
    for i=1,count do
        if not slots[i] then duplicate=true end
    end
    if duplicate or (count~=1 and count~=n) then

        return
    end
    if supportCount==0 then
        for _,image in ipairs(support) do hideOriginal(image) end
    end
    return slots
end

local function weapons(page,root,id,group,cache)
    local n=#group.items
    cache.slots=cache.slots or weaponSlots(root,id,n,group.supportCount)
    local slots=cache.slots
    if not slots then return end
    if #slots==1 and groups[slots[1]] and groups[slots[1]].group==group then
        hideOriginal(slots[1])
        return
    end
    local sprites=cache.sprites
    if not sprites then
        sprites={}
        for i,item in ipairs(group.items) do
            sprites[i] = loadSprite(page,item.hash)
            if not sprites[i] then return nil end
        end
        cache.sprites=sprites
    end
    if #slots == 1 and n>1 then
        groups[slots[1]]={group=group,icons=splitImages(slots[1],'AstraliaWeapon',sprites)}
        hideOriginal(slots[1])
    elseif #slots>=n then
        for i,sprite in ipairs(sprites) do
            bindImage(slots[i],sprite)
        end
    end
end

local nativeVerified, tabSeen, pendingSince = false, false, nil

local function checkMixed(root,name)
    if root.gameObject.activeInHierarchy==false then return end
    local panelType=tryGet(function() return typeof(M.MonoGachaPanel) end)
    local panel=root.gameObject:GetComponent(panelType or 'MonoGachaPanel')
    if not panel and name==mixedPrefab and panelType then
        panel=root.gameObject:GetComponentInChildren(panelType)
    end
    if not panel then return end
    local title
    if titleProperty~='' then
        local ok,value=pcall(function() return panel[titleProperty] end)
        if ok then title=value end
    end
    if not title and panel.get_TitleTextID then title=panel:get_TitleTextID() end
    if title~=mixedTitle and name~=mixedPrefab then return end
    local matched,seen=false,{}
    local images=imageComponents(root)
    for i=0,images.Length-1 do
        local image=images[i]
        local sprite=image.overrideSprite or image.sprite
        if sprite and image.gameObject.activeInHierarchy then
            local key=tostring(sprite.name)
            if key==mixedBackground or (sprite.texture and sprite.texture.name==mixedBackground) then
                matched=true
                break
            end
            if #seen<3 and key:lower():find('bg',1,true) then seen[#seen+1]=key end
        end
    end
    if name==mixedPrefab and matched and title==mixedTitle then
        nativeVerified=true
        return
    end
    return true
end

local view,panels={},{}
local function container(page,property,getter)

    return tryGet(function() return page[property] end)
        or tryGet(function() return page[getter](page) end)
        or tryGet(function() return page[getter:match('^get_(.+)$')] end)
end
local function containers(page)
    local host=container(page,panelProperty,panelGetter)
    local scroller=container(page,gridProperty,gridGetter)
    local grid=scroller and tryGet(function() return scroller.transform end)
    if host and not tryGet(function() return host.childCount end) then host=nil end
    return host or page.transform,grid or page.transform
end

local function hierarchyChanged(node,children)
    if not children or #children~=node.childCount then return true end
    for i,child in ipairs(children) do
        if node:GetChild(i-1)~=child then return true end
    end
    return false
end
local function childrenOf(node)
    local children={}
    for i=0,node.childCount-1 do children[i+1]=node:GetChild(i) end
    return children
end

local function updatePage(page)
    local host,grid=containers(page)
    if view.host~=host or view.grid~=grid then
        view={host=host,grid=grid}
        panels={}
    end
    local mismatch
    local function panel(root)
        if root.gameObject.activeInHierarchy==false then return true end
        local panelName = tostring(root.name):gsub('%s*%(Clone%)$', '')
        local id = panelName:match('^GachaShowPanel_([A-Za-z0-9_]+)$')
        local avatar = id and artwork[id]
        if hasMixed and not nativeVerified and not avatar then
            local ok,result=pcall(checkMixed,root,panelName)
            if ok then mismatch=mismatch or result else  end
        end
        if hasMixed and panelName==mixedPrefab then return true end
        if not avatar then return end
        local cache=panels[root]
        if not cache or cache.group~=avatar or cache.count~=root.childCount then
            cache={group=avatar,count=root.childCount}
            panels[root]=cache
            panelStates[root]=nil
        end
        if avatar.sprite == '@weapon' then
            local ok,err = pcall(weapons,page,root,id,avatar,cache)
            return true
        end
        local accent,native=avatar.accent,false
        if avatar.element then
            local style=elementStyle(avatar.element)
            accent=style.color
            native=panelStyle(page,root,avatar.element,style)
        end
        if not cache.main then
          cache.backgrounds,cache.labels,cache.supporting,cache.frame,cache.split={},{},{},nil,nil
          visitSpriteImages(root, function(image, sprite)
            local name = tostring(image.gameObject.name)
            local normalized=name:lower():gsub('[^%w]','')
            local index=tonumber(normalized:match('^up(%d+)image$'))
            if index==1 then cache.main=image;return end
            if index and index>1 then cache.supporting[index]=image;return end
            local row,number=normalized:match('^up(%d+)image(%d+)$')
            if row and tonumber(row)>1 then
                cache.supporting[tonumber(number)+1]=image
                return
            end
            if name:match('^Astralia') then return end
            local source=image.sprite
            local function isBackground(value)
                local s=tostring(value):lower()
                return s:match('^ui_gachashowpanel_bg') or s:match('^ui_gachashowpanel_[%w_]+_bg')
                    or s:match('^ui_gachashowpanel_[%w_]*frame') or s:match('^ui_gachashowpanel_[%w_]*background')
            end
            local node=name:lower()
            local frameNode=node:find('bg',1,true) or node:find('background',1,true) or node:find('frame',1,true)
            if ribbonRole(image) then
                cache.labels[#cache.labels+1]=image
            elseif frameNode or (source and (isBackground(source.name) or
                 (source.texture and isBackground(source.texture.name)))) then
                if frameKey(source) then
                    assert(not cache.frame,'')
                    cache.frame=image
                end
                if node=='imgbgright' then cache.split=true end
                cache.backgrounds[#cache.backgrounds+1] = image
            end
          end,true,true)
        end
        local main,backgrounds,labels=cache.main,cache.backgrounds,cache.labels
        if main then
            swap(page, main, main.overrideSprite or main.sprite, avatar, avatar.layout)
            for index,supporting in pairs(cache.supporting) do
                local item=avatar.items[index]
                if item then
                    swap(page,supporting,supporting.overrideSprite or supporting.sprite,item)
                elseif avatar.supportCount==0 then
                    hideOriginal(supporting)
                end
            end
        else

        end

        if avatar.element and cache.frame and (not cache.split or select(2,frameKey(cache.frame.sprite))) then
            applyNativeFrame(cache,avatar.element,id)
        elseif accent then
            cache.ink=cache.ink or ink(accent,labels)
            accent=cache.ink
            for _,label in ipairs(labels) do
                local ok,err=pcall(tintFrame,label,accent)
            end
            if #labels==0 then  end
            local changed,missing=0,{}
            for _,background in ipairs(backgrounds) do
                local ok,done = pcall(applyFrameAccent,background,accent)
                if ok and done then changed=changed+1
                elseif not ok then
                elseif #missing<3 then
                    local source=background.sprite
                    local name=tostring(background.gameObject.name)..'/'..tostring(source and source.name)
                    missing[#missing+1]=name
                    if source and tostring(source.name):lower():match('^ui_gachashowpanel_') then
                        local tex=source.texture
                        local assembly=tryGet(function() return tex:GetType().Assembly end)
                        local rt=tryGet(function() return assembly:GetType('UnityEngine.RenderTexture') end)

                    end
                end
            end
            if changed==0 then

            end
        end
        return true
    end
    local function inspect(root)
        local ok,done=pcall(panel,root)
        if ok then return done end
        panels[root]=nil
        view.children=nil

        return true
    end

    if hierarchyChanged(host,view.children) or
       (view.parent and hierarchyChanged(view.parent,view.siblings)) or
       (#view.roots==0 and U.Time.realtimeSinceStartup>=view.searchAt) then
        view.children,view.roots=childrenOf(host),{}
        view.parent,view.siblings=nil,nil
        view.searchAt=U.Time.realtimeSinceStartup+pollDelay
        visitTree(host,function(root)
            if tostring(root.name):match('^GachaShowPanel_') then
                view.roots[#view.roots+1]=root
                if root.parent and root.parent~=host then
                    view.parent,view.siblings=root.parent,childrenOf(root.parent)
                end
                return true
            end
        end)
    end
    for _,root in ipairs(view.roots) do inspect(root) end
    if mismatch and not nativeVerified then
        pendingSince=pendingSince or U.Time.realtimeSinceStartup
        if U.Time.realtimeSinceStartup-pendingSince>2 then  end
    else pendingSince=nil end
    local function previewName(sprite)
        return sprite and tostring(sprite.name):gsub('%s*%(Clone%)$','') or ''
    end
    local function preview(image, previous)
        local saved=tabs[image]
        local source=image.sprite
        local override=image.overrideSprite
        if saved then
            if saved.direct and source==saved.art and override==saved.art then return end
            local rebound=saved.direct and source~=saved.art
            if rebound then saved.originalOverride=nil
            elseif saved.direct then source=saved.source end
            if saved.direct and override==saved.art then override=saved.originalOverride end

            if rebound or source~=saved.source or (override and override~=source and override~=saved.originalOverride) then
                releaseTab(image,saved)
                source,override=image.sprite,image.overrideSprite
                saved=nil
            end
        end
        local spriteName=previewName(override or source)
        if not previewIds[spriteName] and spriteName~=mixedPreview then spriteName=previewName(source) end
        if not previewIds[spriteName] and spriteName~=mixedPreview then
            local atlasName=previewName(tryGet(function() return (override or source).texture end))
            if (previewIds[atlasName] or atlasName==mixedPreview) and (grid~=page.transform or inTab(page,image)) then spriteName=atlasName end
        end
        if hasMixed and spriteName==mixedPreview then tabSeen=true; return end
        local id = previewIds[spriteName]
        if id and artwork[id] then

            if not saved and grid==page.transform and not spriteName:match('^UI_Tab_') and not inTab(page,image) then return end
            if artwork[id].sprite:sub(1,1)=='@' then
                local ok,err=pcall(updateTab,page,image,artwork[id])
            else
                swap(page, image, previous, artwork[id])
            end
        end
    end
    if hierarchyChanged(grid,view.gridChildren) then
        view.gridChildren=childrenOf(grid)
        view.previews={}
        visitSpriteImages(grid,function(image,sprite)
            local name=previewName(sprite)
            if tabs[image] or previewIds[name] or name==mixedPreview or name:match('^UI_Tab_')
                or (grid~=page.transform and not tostring(image.gameObject.name):match('^Astralia'))
                or inTab(page,image) then
                view.previews[#view.previews+1]=image
            end
        end,true,true)
        if #view.previews==0 then view.gridChildren=nil end
    end
    for _,image in ipairs(view.previews) do
        local sprite=image.overrideSprite or image.sprite
        if sprite and image.gameObject.activeInHierarchy~=false then preview(image,sprite) end
    end
    return ''
end

local livePage
local function refresh()
    if not next(artwork) and not hasMixed then return '' end
    if livePage then
        if tryGet(function() return livePage.gameObject.activeInHierarchy end) then
            return updatePage(livePage),true
        end
        livePage=nil
    end
    local pageType=tryGet(function() return typeof(M.MonoInLevelGachaPage) end)
    if not pageType then error('',0) end
    local pages = U.GameObject.FindObjectsOfType(pageType)
    if pages.Length > 0 then
        pcall(function() xlua.private_accessible(M.MonoSpriteProxy) end)
        pcall(function() xlua.private_accessible(M.MonoInLevelGachaPage) end)
        if pages[0].gameObject then livePage=pages[0] end
        return updatePage(pages[0]), true
    end
    return ''
end

local function releaseMasks()
    if owner.released then return end
    owner.released=true
    if owner.detach then pcall(owner.detach); owner.detach=nil end
    if owner.actor then
        pcall(function() owner.actor:UnCallFunc(owner.poll) end)
        owner.actor=nil
    end
    for key,work in pairs(pendingMasks) do
        pcall(function() U.Object.Destroy(work.tex) end)
        pendingMasks[key]=nil
    end
    for image,saved in pairs(artSlots) do
        pcall(function()
            local own=image.overrideSprite==saved.art
            if image.sprite==saved.art then image.sprite=saved.source end
            if own then image.overrideSprite=image.sprite==saved.source and saved.override or nil end
            image.preserveAspect=saved.aspect
        end)
    end
    for _,group in pairs(groups) do
        for _,icon in ipairs(group.icons) do pcall(function() icon.gameObject:SetActive(false) end) end
    end
    for image,enabled in pairs(hidden) do
        pcall(function() image.enabled=enabled end)
    end
    for image,badge in pairs(badges) do
        pcall(function()
            if image.overrideSprite==badge.applied then image.overrideSprite=badge.original end
        end)
    end
    for image,tint in pairs(tints) do
        pcall(restoreTint,image,tint)
    end
    for image,saved in pairs(tabs) do
        pcall(releaseTab,image,saved)
    end
    for image,mask in pairs(maskedImages) do
        pcall(function() if image.overrideSprite==mask then image.overrideSprite=nil end end)
    end
    for image,saved in pairs(frameOverrides) do
        pcall(function()
            if image.overrideSprite==saved.applied then image.overrideSprite=saved.original end
        end)
    end
    for _,d in pairs(donors) do releaseDonor(d) end
    for id,mask in pairs(masks) do
        if mask then
            U.Object.Destroy(mask.texture)
            U.Object.Destroy(mask)
        end
        masks[id]=nil
    end
end
local seen, start, lastOpen = false, U.Time.realtimeSinceStartup, nil
local function schedule(poll)
    if owner.detach then return true end
    local function render()
        if owner.released then return end
        if next(pendingMasks) then advanceMask() end
        if U.Time.realtimeSinceStartup-owner.last>=pollDelay then poll() end
    end

    if not owner.checkedCanvas then
        owner.checkedCanvas=true
        if pcall(function() U.Canvas.add_willRenderCanvases(render) end) then
            owner.detach=function() U.Canvas.remove_willRenderCanvases(render) end
        elseif pcall(function() U.Canvas.willRenderCanvases('+',render) end) then
            owner.detach=function() U.Canvas.willRenderCanvases('-',render) end
        end
        if owner.detach then return true end
    end
    local actor=rawget(_G,'globalActor')
    if actor then
        local delay=next(pendingMasks) and 0 or pollDelay
        local ok,handle=pcall(function() return actor:CallDelay(delay,poll) end)
        if ok and handle and handle~=-1 then owner.actor=actor;return true end
    end
    return false
end
local function poll()
    if rawget(_G, key) ~= poll then releaseMasks(); return end
    if owner.actor and owner.last and next(pendingMasks) then
        advanceMask()
        if next(pendingMasks) and U.Time.realtimeSinceStartup-owner.last<pollDelay and schedule(poll) then return end
    end
    owner.last=U.Time.realtimeSinceStartup
    local ok, result, open = pcall(refresh)
    local pending = not seen and U.Time.realtimeSinceStartup - start < 5
    seen = seen or open
    if not ok then view,panels={},{};  end
    if open then lastOpen = U.Time.realtimeSinceStartup end
    local retry = not ok and lastOpen and U.Time.realtimeSinceStartup - lastOpen < 5
    if open or pending or retry then
        if schedule(poll) then return result end

        owner.last=nil
        return result
    end
    releaseMasks()
    rawset(_G, key, nil)
    rawset(_G, ownerKey, nil)
    return result
end
owner.poll,owner.release=poll,releaseMasks
owner.refresh=function(reset)
    if reset then view,panels={},{} end
    local ok,result,open=pcall(refresh)
    if open then seen=true; lastOpen=U.Time.realtimeSinceStartup end
    if not ok then view,panels={},{};  end
end
owner.ready=function()
    if owner.released or rawget(_G,key)~=poll then return end
    if not owner.last then poll() else owner.refresh() end
end
rawset(_G, key, poll)
rawset(_G,ownerKey,owner)
return poll()
end
rawset(_G,key..'Binding',install)
return install()
