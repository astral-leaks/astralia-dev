local U,M=CS.UnityEngine,CS.MoleMole
local mode='ASTRALIA_BOSS_COMBAT_MODE'
local key='__astralia_native_boss_combat'
local function alive(v) return v and not v:Equals(nil) end

local function remove_graphics(s)
 for _,node in pairs({s.caption,s.track,s.shieldLabel,s.shieldTrack,s.nailLabel,s.nailTrack}) do
  if alive(node) then node.gameObject:SetActive(false); U.Object.Destroy(node.gameObject) end
 end
 s.caption,s.track,s.fill,s.shieldTrack,s.shieldFill,s.shieldLabel=nil,nil,nil,nil,nil,nil
 s.nailLabel,s.nailTrack,s.nailFill=nil,nil,nil
 s.theme,s.page,s.nodes,s.unavailable,s.lastDisplay=nil,nil,nil,nil,nil
 s.builtin=nil
end
local function clearLegend(s)
 if alive(s.legendMark) then s.legendMark:SetActive(false) end
 if alive(s.legendLabel) and s.legendLabel.text==s.legendText then s.legendLabel.text=s.legendOriginal end
 s.legendMark,s.legendLabel,s.legendText,s.legendOriginal=nil,nil,nil,nil
end
local function release(s)
 clearLegend(s)
 s.legend=nil
 remove_graphics(s)
 if alive(s.written) and s.written.text==s.title then s.written.text=s.original end
 s.written,s.title,s.entity,s.ratio,s.quest,s.charge,s.warned=nil,nil,nil,nil,nil,nil,nil
 s.nail,s.nailOwner=nil,nil
 s.nativeOnly=nil
 s.activePage=nil
end
local function bars(s,page)
 if not alive(s.page) or not s.page:Equals(page) or not s.nodes or #s.nodes==0 then
  s.page,s.nodes=page,{}
  local nodes=page:GetComponentsInChildren(typeof(U.Transform),true)
  for i=0,nodes.Length-1 do
   local node=nodes[i]
   if node.name=='BossHPBar' or node.name=='BossHPBar_Moon' then
    table.insert(s.nodes,node.gameObject)
   end
  end
 end
 return s.nodes
end
local function visible(node)
 if not alive(node) or not node.gameObject.activeInHierarchy then return false end
 local tr=node.transform
 while alive(tr) do
  local group=tr:GetComponent('CanvasGroup')
  if alive(group) and group.enabled~=false then
   if group.alpha<=0 then return false end
   if group.ignoreParentGroups then break end
  end
  tr=tr.parent
 end
 return true
end
local function legendBadge(s,page)
 local main=page:GetComponent('MonoInLevelMainPage')
 local panel=alive(main) and main:get_combatBars()
 if not alive(panel) or not visible(panel) then clearLegend(s);return end
 local ok,mark=pcall(function() return panel.localLegendMark end)
 if ok and alive(mark) then
  if s.legendLabel or (alive(s.legendMark) and not s.legendMark:Equals(mark)) then clearLegend(s) end
  if not mark.activeSelf then mark:SetActive(true);s.legendMark=mark end
  return
 end
 local label=panel.combatName
 if not alive(label) or not visible(label) or not label.text or label.text=='' then clearLegend(s);return end
 if alive(s.legendLabel) and s.legendLabel:Equals(label) and label.text==s.legendText then return end
 clearLegend(s)
 s.legendOriginal,s.legendLabel=label.text,label
 s.legendText='◆ 地方伝説  '..label.text
 label.text=s.legendText
end
local function native_health(item,theme)
 if alive(item.canvasGroup) and item.canvasGroup.alpha<=0 then return false end
 local tracks=item:GetComponentsInChildren(typeof(M.MonoTransitionalReduceBar),false)
 for i=0,tracks.Length-1 do
  local track=tracks[i]
  if track.enabled and visible(track) then
   if not theme or not theme.Image.type then return false end
   local images=track:GetComponentsInChildren(theme.Image.type,false)
   for j=0,images.Length-1 do
    local image=images[j]
    if image.enabled and image.color.a>0 and image.fillAmount>0 and visible(image)
      and image.rectTransform.rect.width>0 and image.canvasRenderer:GetAlpha()>0 then return true end
   end
  end
 end
 return false
end
local function native_name(s,page)
 for _,bar in ipairs(bars(s,page)) do
  if not alive(bar) then s.nodes=nil
  elseif bar.activeInHierarchy then
   local items=bar:GetComponentsInChildren(typeof(M.MonoCombatBars),false)
   for i=0,items.Length-1 do
    local item=items[i]
    local text=item.combatName
    if alive(text) then
     if (s.quest and text.text~=s.title) or not text.text or not text.text:find('%S') or text.text=='BOSS NAME' then
      if not alive(s.written) or not s.written:Equals(text) then s.written,s.original=text,text.text or '' end
      text.text=s.title
     end
     if alive(item.nameGO) and not item.nameGO.activeSelf then item.nameGO:SetActive(true) end
     if text.enabled and visible(text) then
      if not s.quest then return true,true end
      local ok,hp=pcall(native_health,item,s.theme)
      return true,ok and hp
     end
    end
   end
  end
 end
 return false,false
end

local function renderer(page,class,asText)
 local result={class=class}
 local ok,kind=pcall(function()
  local assembly=class=='SimpleText' and 'Assembly-CSharp' or 'UnityEngine.UI'
  return CS.System.Type.GetType('UnityEngine.UI.'..class..', '..assembly)
 end)
 if not ok or not kind then ok,kind=pcall(function() return typeof(U.UI[class]) end) end
 if ok and kind then result.type=kind end
 local function leaf(component)
  return component.transform.childCount==0 and component.gameObject:GetComponents(typeof(U.Component)).Length==3
 end
 local function consider(component)
  if not alive(component) or (asText and not alive(component.font)) then return end
  local active=component.enabled and component.gameObject.activeInHierarchy and alive(component.canvas)
  if not result.template or active then
   result.template=component
  end

  local checked,safe=pcall(leaf,component)
  if checked and safe then
   result.leaf=component
   return active
  end
 end
 if result.type then
  local found,list=pcall(function() return page:GetComponentsInChildren(result.type,true) end)
  if found and list then
   for i=0,list.Length-1 do if consider(list[i]) then break end end
  else result.type=nil end
 end
 if not result.leaf then
  local function visit(node)
   local found,component=pcall(function() return node:GetComponent(class) end)
   if found and consider(component) then return true end
   for i=0,(node.childCount or 0)-1 do
    if visit(node:GetChild(i)) then return true end
   end
  end
  visit(page.transform)
 end
 if result.template and not result.type then
  local resolved,actual=pcall(function() return result.template:GetType() end)
  if resolved and actual then result.type=actual end
 end
 return result
end
local function findRenderer(page,class,asText)
 local ok,source=pcall(renderer,page,class,asText)
 if ok then return source end
 return {class=class,problem=tostring(source)}
end

local function hpTemplate(page)
 local fallback
 local function visit(tr,match)
  local name=string.lower(tostring(tr.name or ''))
  if name:find('astraliaencounter',1,true) or name:find('encounterhealth',1,true)
    or name:find('encountershield',1,true) then return end
  local health=match or name:find('hp',1,true) or name:find('health',1,true)
  local ok,bar=pcall(function() return tr:GetComponent('MonoTransitionalReduceBar') end)
  if ok and alive(bar) then
   if health and not name:find('shield',1,true) then return bar end
   fallback=fallback or bar
  end
  for i=0,(tr.childCount or 0)-1 do
   local found=visit(tr:GetChild(i),health)
   if found then return found end
  end
 end
 return visit(page.transform) or fallback
end
local function style(page,quest)
 local theme={}
 if quest then
  local ok,bar=pcall(hpTemplate,page)
  if ok then theme.prototype=bar end
 end
 theme.Image=findRenderer(page,'Image',false)
 local text=findRenderer(page,'SimpleText',true)
 if not text.template then text=findRenderer(page,'Text',true) end
 theme.text=text
 local canvas=text.template and text.template.canvas
 if not alive(canvas) and theme.Image.template then canvas=theme.Image.template.canvas end
 if not alive(canvas) then
  local tr=page.transform
  while alive(tr) and not alive(canvas) do
   canvas=tr:GetComponent('Canvas')
   tr=tr.parent
  end
 end
 if alive(canvas) and alive(canvas.rootCanvas) then canvas=canvas.rootCanvas end
 theme.canvas=canvas
 theme.parent=alive(canvas) and canvas.transform or page.transform
 return theme
end
local function position(rect,parent,y,width,height)
 rect:SetParent(parent,false)
 rect.anchorMin,rect.anchorMax=U.Vector2(0.5,1),U.Vector2(0.5,1)
 rect.pivot,rect.anchoredPosition=U.Vector2(0.5,1),U.Vector2(0,-y)
 rect.sizeDelta=U.Vector2(width,height)
 rect:SetAsLastSibling()
end
local function discard(obj)
 if alive(obj) then obj:SetActive(false); U.Object.Destroy(obj) end
end
local function builtinMeter(theme,value,name,y,width,height,color)
 local obj=U.Object.Instantiate(theme.prototype.gameObject)
 local ok,bar=pcall(function()
  obj.name=name
  local control=assert(obj:GetComponent('MonoTransitionalReduceBar'),'')
  position(obj.transform,theme.parent,y,width,height)
  local group=obj:GetComponent('CanvasGroup')
  if alive(group) then group.alpha=1; group.blocksRaycasts=false end
  obj:SetActive(true)
  control.enabled=true
  control:ShowFill(true)
  control:InitFill(value)
  pcall(function() control:set_fillColor(color) end)
  return control
 end)
 if not ok then discard(obj);error('',0) end
 return bar
end
local function graphic(name,source,init)
 local obj
 local ok,g=pcall(function()
  local control
  if source.type and not source.rejected then
   obj=U.GameObject(name)
   local added,value=pcall(function() return obj:AddComponent(source.type) end)
   if added and alive(value) then control=value
   else source.rejected=true; discard(obj); obj=nil end
  end
  if not control then

   local sample=source.leaf
   assert(alive(sample) and sample.transform.childCount==0 and
    sample.gameObject:GetComponents(typeof(U.Component)).Length==3,'')
   obj=U.Object.Instantiate(sample.gameObject)
   obj.name=name
   control=assert(obj:GetComponent(source.class),'')
   control.enabled=true
   control.material=nil
   if source.class=='Image' then control.overrideSprite=nil; control.sprite=nil
   elseif source.class=='RawImage' then control.texture=nil end
  end
  control.raycastTarget,control.maskable=false,false
  control.canvasRenderer:SetAlpha(1)
  init(control)
  obj:SetActive(true)
  return control
 end)
 if not ok then discard(obj); error('',0) end
 return g
end
local function label(theme,name,y,size)
 return graphic(name,theme.text,function(text)
  position(text.rectTransform,theme.parent,y,720,size+12)
  local template=theme.text.template
  if theme.text.class=='SimpleText' then
   text.shader=template.shader
   text.outlineEnabled,text.outlineColor,text.outlineDistance=template.outlineEnabled,template.outlineColor,template.outlineDistance
  end
  text.font,text.fontSize,text.color=template.font,size,U.Color.white
  text.alignment=U.TextAnchor.MiddleCenter
 end)
end
local function meter(theme,source,name,y,width,height,color)
 local track=graphic(name,source,function(g)
  position(g.rectTransform,theme.parent,y,width,height)
  g.color=U.Color(0.08,0.07,0.09,0.9)
 end)
 local ok,fill=pcall(graphic,name..'Fill',source,function(g)
  g.color=color
  local rect=g.rectTransform
  rect:SetParent(track.rectTransform,false)
  rect.anchorMin,rect.anchorMax=U.Vector2(0,0),U.Vector2(1,1)
  rect.offsetMin,rect.offsetMax=U.Vector2(0,0),U.Vector2(0,0)
 end)
 if not ok then discard(track.gameObject); error('',0) end
 return track,fill.rectTransform
end
local function drawBar(s,track,fill,show,value,...)
 if show and not alive(s[track]) and alive(s.theme.prototype) and not s.unavailable['native'..track] then
  local ok,bar=pcall(builtinMeter,s.theme,value,...)
  if ok then
   s.builtin=s.builtin or {}
   s.builtin[track]=true
   s[track]=bar
  else s.unavailable['native'..track]=tostring(bar) end
 end
 if s.builtin and s.builtin[track] then
  if alive(s[track]) then
   s[track].gameObject:SetActive(show)
   if not show then return false end
   local ok=pcall(function() s[track]:UpdateFill(value) end)
   if ok then return true end
   discard(s[track].gameObject)
   s[track]=nil
  end
  s.builtin[track]=nil
 end
 if show and not alive(s[track]) and not s.unavailable[track] then
  local theme=s.theme
  local ok,node,rect=pcall(meter,theme,theme.Image,...)
  if not ok then
   local reason=node
   if not theme.raw then theme.raw=findRenderer(s.page,'RawImage',false) end
   ok,node,rect=pcall(meter,theme,theme.raw,...)
   if not ok then node=tostring(reason)..' / '..tostring(node) end
  end
  if ok then s[track],s[fill]=node,rect
  else
   s.unavailable[track]=true

  end
 end
 if not alive(s[track]) then return false end
 s[track].gameObject:SetActive(show)
 if show then s[fill].anchorMax=U.Vector2(value,1) end
 return show
end
local function drawLabel(s,key,show,caption,...)
 if show and alive(s.theme.text.template) and not alive(s[key]) and not s.unavailable[key] then
  local ok,text=pcall(label,s.theme,...)
  if ok then s[key]=text else s.unavailable[key]=true;  end
 end
 if alive(s[key]) then
  s[key].gameObject:SetActive(show)
  if show and s[key].text~=caption then s[key].text=caption end
 end
end
local function percentage(value)
 return string.format('%.1f',value*100):gsub('%.0$','')..'%'
end
local function readout(value)
 local n=math.floor(value*10)
 return string.rep('■',n)..string.rep('□',10-n)..' '..percentage(value)
end
local function display(s,nameVisible,hpVisible)
 local caption=nameVisible and '' or s.title
 if s.quest then
  local hp=drawBar(s,'track','fill',not hpVisible,s.ratio,'EncounterHealth',78,720,12,U.Color(0.94,0.31,0.27,1))
  if not hpVisible and not hp then caption=caption..'  HP '..readout(s.ratio) end
 end
 drawLabel(s,'caption',caption~='',caption,'astraliaEncounterTitle',36,26)
 if s.quest and s.charge~=nil then
  local shield=drawBar(s,'shieldTrack','shieldFill',true,s.charge,'EncounterShield',126,320,7,U.Color(0.43,0.84,1,1))
  drawLabel(s,'shieldLabel',true,'シールド  '..(shield and percentage(s.charge) or readout(s.charge)),'astraliaEncounterShield',94,18)
 end
 if s.quest and (s.nail or s.nailTrack or s.nailLabel) then
  local active=s.nail~=nil and s.nail>0
  local nail=drawBar(s,'nailTrack','nailFill',active,s.nail or 0,'astraliaEncounterNail',171,320,7,U.Color(1,0.73,0.31,1))
  drawLabel(s,'nailLabel',active,'断罪の釘  '..(nail and percentage(s.nail) or readout(s.nail or 0)),'astraliaEncounterNailLabel',137,18)
 end
 if s.quest then
  local hp=hpVisible and 'native' or (alive(s.track) and 'bar' or (alive(s.caption) and 'text' or 'missing'))
  local shield=s.charge==nil and 'pending' or (alive(s.shieldTrack) and 'bar' or (alive(s.shieldLabel) and 'text' or 'missing'))
  local status='hp='..hp..' shield='..shield
  if s.lastDisplay~=status then
   s.lastDisplay=status

  end
 end
end
local state=rawget(_G,key)
local ok,err=pcall(function()
 if state and state.version~=7 then

  local subscribed=state.dispatch or state.render
  if subscribed then
   pcall(function() U.Canvas.remove_willRenderCanvases(subscribed) end)
   pcall(function() U.Canvas.willRenderCanvases('-',subscribed) end)
  end
  for group,alpha in pairs(state.hidden or {}) do
   if alive(group) then group.alpha=alpha end
  end
  release(state)
  state=nil
 end
 if not state then
  state={hidden={},version=7}
  rawset(_G,key,state)
  state.refresh=function()
   if state.nativeOnly then return end
   if state.theme and (not alive(state.theme.text.template) or not alive(state.theme.canvas) or next(state.unavailable)) then
    remove_graphics(state)
   end
  end
  local function update()
   local combat=state.quest or M.Miscs.IsLocalAvatarInCombat()
   if state.legend then
    if not combat then clearLegend(state);return end
    local frame=U.Time.frameCount
    if state.nextCheck and frame<state.nextCheck then return end
    state.nextCheck=frame+10
    local page=U.GameObject.Find('Canvas/Pages/InLevelMainPage')
    if alive(page) and page.activeInHierarchy then legendBadge(state,page) else clearLegend(state) end
    return
   end
   if not combat and not state.wasCombat and not state.forced and not state.title then return end
   local page=state.activePage
   if not alive(page) or not page.activeInHierarchy then
    page=U.GameObject.Find('Canvas/Pages/InLevelMainPage')
    if not alive(state.activePage) or not state.activePage:Equals(page) then
     for group,alpha in pairs(state.hidden) do
      if alive(group) then group.alpha=alpha end
      state.hidden[group]=nil
     end
    end
    state.activePage=page
   end
   if not alive(page) then
    if state.title then remove_graphics(state); state.theme=nil end
    return
   end
   if state.page and (not alive(state.page) or not state.page:Equals(page)) then
    remove_graphics(state); state.theme=nil
   end
   local prepared=rawget(_G,'__astralia_stygian_boss_containers')
   local preparing=not state.quest and prepared and alive(prepared.page)
   if state.forced or (state.wasCombat and not combat and not state.title) then
    for _,bar in ipairs(bars(state,page)) do
     if alive(bar) then
      local group=bar:GetComponent('CanvasGroup') or bar:AddComponent(typeof(U.CanvasGroup))
      if group and state.hidden[group]==nil then state.hidden[group]=group.alpha; group.alpha=0 end
     end
    end
    state.wasCombat,state.forced=false,false
   elseif (combat or state.title) and not preparing then
    for group,alpha in pairs(state.hidden) do
     if alive(group) then group.alpha=alpha end
     state.hidden[group]=nil
    end
    state.wasCombat=combat
   end
   if state.title and not preparing then
    local frame=U.Time.frameCount
    if state.nextCheck and frame<state.nextCheck then return end
    state.nextCheck=frame+10
    if state.nativeOnly then

     local ok,main=pcall(function() return page:GetComponent('MonoInLevelMainPage') end)
     if ok and alive(main) then
      pcall(function()
       local item=main:get_combatBars()
       if not alive(item) then return end
       main:set_showCombatBars(true)
       item:set_showHPBar(true)
       if alive(item.combatName) then item.combatName.text=state.title end
       local bar=item:get_hpBar()
       if alive(bar) then bar:ShowFill(true);bar:UpdateFill(state.ratio) end
      end)
     end
     return
    end
    if not state.theme or not alive(state.theme.parent) then
     state.page,state.theme,state.unavailable=page,style(page,state.quest),{}
    end
    local found,name,hp=pcall(native_name,state,page)
    display(state,found and name,found and hp)
   elseif alive(state.caption) then state.caption.gameObject:SetActive(false) end
  end
  local function render()
   local frame=U.Time.frameCount
   if state.frame==frame then return end
   state.frame=frame
   local rendered,problem=pcall(update)
  end

  state.render=function() state.frame=nil;render() end
  state.dispatch=render
  local added=pcall(function() U.Canvas.add_willRenderCanvases(render) end)
  if not added then added=pcall(function() U.Canvas.willRenderCanvases('+',render) end) end

  state.subscribed=added
 end
 local legendOwner,legendId=mode:match('^legend:(%d+):(%d+)$')
 local entity,title=mode:match('^bind:(%d+):(.+)$')
 local nativeOnly=mode:match('^native:')~=nil
 local quest=nativeOnly or mode:match('^quest:')~=nil
 if nativeOnly then entity,title=mode:match('^native:(%d+):(.+)$')
 elseif quest then entity,title=mode:match('^quest:(%d+):(.+)$') end
 if legendOwner then
  release(state)
  state.entity,state.legend,state.nextCheck=legendOwner,legendId,nil
 elseif entity then
  release(state)
  state.theme=nil
  state.quest,state.ratio=quest,quest and 1 or nil
  state.nativeOnly=nativeOnly
  state.entity,state.title,state.nextCheck,state.forced=entity,title,nil,false
 elseif mode=='exit' then release(state); state.forced=true
 elseif mode=='watch' then state.forced=false
 elseif state.entity and mode=='end:'..state.entity then release(state) end
 state.render()
end)
