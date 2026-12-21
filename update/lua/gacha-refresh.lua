local owner=rawget(_G,'AstraliaWishArtOwner')
if owner and not owner.released and owner.ready then return owner.ready() end
local install=rawget(_G,'AstraliaWishArtBinding')
if type(install)=='function' then return install() end
error('',0)
