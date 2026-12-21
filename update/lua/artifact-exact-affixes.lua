local entries='ASTRALIA_EXACT_AFFIX_ROWS'
local ok,err=pcall(function()
 local holder=CS.OHCKPDMBKJO
 local rowType=CS.OBGMNAGILIO
 xlua.private_accessible(holder)
 xlua.private_accessible(rowType)
 local dictionary=assert(holder.AHKKMGELCCK,'')
 local rows={}
 for id,template,value in string.gmatch(entries,'(%d+),(%d+),([^;]+)') do
  id,template,value=tonumber(id),tonumber(template),tonumber(value)
  local source=assert(holder.HBFOJHCAIJL(template),'')
  local row=rowType()
  row.GCIPFOJCOKG=CS.HJIABDGEFOF(value)
  row.MHABCKPDKDG=source.MHABCKPDKDG
  row.ILAAFHNAIIG=CS.DAIPKKADBLL(id)
  row.PLAGBNFEIBC=source.PLAGBNFEIBC
  row.KEGLJMABGFF=source.KEGLJMABGFF
  rows[#rows+1]={id,row}
 end
 for _,entry in ipairs(rows) do
  dictionary:Remove(entry[1])
  dictionary:Add(entry[1],entry[2])
  assert(holder.HBFOJHCAIJL(entry[1]),'')
 end
end)
if not ok then

end
