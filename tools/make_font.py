"""Makes app/assets/headline.ttf: the bold, Latin part of Baloo 2 (Ek Type, SIL Open Font Licence 1.1).
Run:  python tools/make_font.py <Baloo2[wght].ttf from github.com/google/fonts/ofl/baloo2>"""
import pathlib, sys
from fontTools import subset, ttLib
from fontTools.varLib import instancer

f = instancer.instantiateVariableFont(ttLib.TTFont(sys.argv[1]), {"wght": 700})
o = subset.Options(); o.name_IDs = ["*"]; o.layout_features = ["kern"]; o.notdef_outline = True
s = subset.Subsetter(o); s.populate(unicodes=list(range(0x20, 0x7F)) + [0xA0, 0x2013, 0x2018, 0x2019, 0x201C, 0x201D, 0x2026]); s.subset(f)
# A name of its own, so it never mixes with an installed copy. Copyright and licence names stay.
for r in list(f["name"].names):
    if r.nameID in (1, 4, 16): r.string = "Unbreakables Headline"
    elif r.nameID in (2, 17): r.string = "Regular"
    elif r.nameID == 6: r.string = "UnbreakablesHeadline"
    elif r.nameID in (21, 22, 25): f["name"].names.remove(r)
f["OS/2"].usWeightClass = 700
f["OS/2"].fsSelection = 0x40; f["head"].macStyle = 0
# Latin letters need far less height than the Indian scripts this font also serves.
up, down = round(f["head"].unitsPerEm * .88), round(f["head"].unitsPerEm * .3)
f["OS/2"].usWinAscent = f["hhea"].ascent = f["OS/2"].sTypoAscender = up
f["OS/2"].usWinDescent = down; f["hhea"].descent = f["OS/2"].sTypoDescender = -down
f["hhea"].lineGap = f["OS/2"].sTypoLineGap = 0
out = pathlib.Path(__file__).parent.parent / "app/assets/headline.ttf"
f.save(out); print(out.stat().st_size, [str(r) for r in f["name"].names if r.nameID in (0, 1, 13, 14)][:5])
