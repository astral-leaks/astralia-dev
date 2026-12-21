local U=CS.UnityEngine
local key='__astralia_uid_display'
local state=rawget(_G,key) or {}
rawset(_G,key,state)
state.desired='ASTRALIA_UID_DISPLAY_VALUE'

local function alive(object)
 return object and not object:Equals(nil)
end

local function findExact(add)
 for _,root in ipairs({'BetaWatermarkCanvas','BetaWatermarkCanvasV2'}) do
  for _,ending in ipairs({'(Clone)',''}) do
   local node=U.GameObject.Find('/'..root..ending..'/Panel/TxtUID')
   local label=node and node.activeInHierarchy and node:GetComponent('Text')
   if label then add(label) end
  end
 end
end

local function findVisible(labels,add)
 for i=0,labels.Length-1 do
  local label=labels[i]
  if (label.name=='TxtUID' or string.match(label.text or '','^UID:%s*%d+%s*$'))
    and label.gameObject.activeInHierarchy then
   local node=label.transform
   local found=false
   while alive(node) do
    if string.find(node.name,'BetaWatermarkCanvas',1,true)==1 then
     if label.name=='TxtUID' or string.match(label.text or '','^UID:%s*%d+%s*$') then
      add(label)
      found=true
     end
     break
    end
    node=node.parent
   end

   if not found and string.match(label.text or '','^UID:%s*%d+%s*$') and alive(label.canvas) then
    local canvas=label.canvas.rootCanvas
    local camera=nil
    if canvas.renderMode~=U.RenderMode.ScreenSpaceOverlay then camera=canvas.worldCamera end
    local point=U.RectTransformUtility.WorldToScreenPoint(camera,label.rectTransform.position)
    if point.x>U.Screen.width*0.55 and point.y<U.Screen.height*0.12 then add(label) end
   end
  end
 end
end

local function bind()
 local labels,seen={},{}
 local function add(label)
  if not seen[label] then
   seen[label]=true
   labels[#labels+1]=label
   if state.desired~='' and label.text~=state.desired then label.text=state.desired end
  end
 end

 pcall(findExact,add)
 if #labels>0 then return labels end
 pcall(function() findVisible(U.Object.FindObjectsOfType(typeof(U.UI.Text)),add) end)
 pcall(function()
  if CS.TMPro and CS.TMPro.TextMeshProUGUI then
   findVisible(U.Object.FindObjectsOfType(typeof(CS.TMPro.TextMeshProUGUI)),add)
  end
 end)
 return labels
end

local function setText()
 if state.desired=='' then return end
 local frame=U.Time.frameCount
 if state.frame==frame then return end
 state.frame=frame
 if state.labels and #state.labels>0 then
  local valid=true
  for _,label in ipairs(state.labels) do
   if not alive(label) or not label.gameObject.activeInHierarchy then valid=false
   elseif label.text~=state.desired then label.text=state.desired end
  end
  if valid then return end
 elseif state.rescan and frame<state.rescan then return end
 state.labels=bind()
 if #state.labels==0 then
  state.rescan=frame+30
 end
end

local function render()
 pcall(setText)
end

state.render=render
if not state.refreshSubscribed then
 local function dispatch() state.render() end
 local ok=pcall(function()U.Canvas.add_willRenderCanvases(dispatch)end)
 if not ok then ok=pcall(function()U.Canvas.willRenderCanvases('+',dispatch)end) end
 state.refreshSubscribed=ok
end
state.frame,state.rescan,state.labels=nil,nil,nil
render()
