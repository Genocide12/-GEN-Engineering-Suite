"""Generate this fork's original PNG, ICO and ICNS app icons with Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw
import json
root=Path(__file__).resolve().parents[1]
assets=root/'assets/app-icon'
# Original geometric mark for GEN. This source is not derived from upstream art.
def mark(bg, pad=72):
    im=Image.new("RGBA",(1024,1024),(0,0,0,0))
    d=ImageDraw.Draw(im)
    d.rounded_rectangle((pad,pad,1024-pad-1,1024-pad-1),radius=156,fill=bg)
    d.line([(214,739),(214,286),(530,286),(530,374),(308,374),(308,650),(453,650),(453,545),(386,545)],fill="#eef5ff",width=72,joint="curve")
    d.line([(603,740),(603,295),(810,295)],fill="#71edd4",width=64,joint="curve")
    d.line([(603,514),(793,514)],fill="#71edd4",width=64)
    d.line([(603,740),(810,740)],fill="#71edd4",width=64)
    return im

def resized(im,n):
    return im.resize((n,n),Image.Resampling.LANCZOS)
def save(im,n,name):
    resized(im,n).save(assets/name,optimize=True)
stable=mark("#152748")
night=mark("#39244f")
save(stable,1024,"gencad-1024.png")
save(stable,256,"gencad-256.png")
save(stable,64,"gencad-64.png")
save(mark("#152748",108),512,"gencad-macos-512.png")
save(night,1024,"gencad-nightly-1024.png")
save(night,256,"gencad-nightly.png")
for n in [16,24,32,48,64,128,256,512]:
    save(stable,n,f"hicolor/{n}x{n}/apps/ai.storyteller.gencad.png")
for im, stem in [(stable,"gencad"),(night,"gencad-nightly")]:
    im.save(assets/(stem+".ico"), sizes=[(n,n) for n in [16,20,24,32,40,48,64,128,256]])
    im.save(assets/(stem+".icns"))
(assets/'nightly-provenance.json').write_text(json.dumps({
    "app":"GenCAD", "design":"Original GEN drafting monogram; no upstream trademark artwork used.",
    "stable_background":"#152748", "nightly_background":"#39244f",
    "foreground":["#eef5ff","#71edd4"], "master":"1024 pixels; fixed vector coordinates",
}, indent=2)+'\n')

