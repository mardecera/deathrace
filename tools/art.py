"""Original DEATHRACE artwork. Run with Python 3 and Pillow, from any directory."""

from math import cos, pi, sin
from pathlib import Path
from random import Random
from unicodedata import normalize

from PIL import Image, ImageChops, ImageDraw, ImageOps
import garage
import scenery


OUT = Path(__file__).resolve().parents[1] / "assets" / "art"
NEAREST = Image.Resampling.NEAREST
INK = "100d26"


def rgba(c):
    if isinstance(c, str):
        return tuple(bytes.fromhex(c)) + (255,)
    return c


def mix(a, b, fraction):
    return tuple(round(i + (j - i) * fraction) for i, j in zip(rgba(a), rgba(b)))


def ramp(stops, y):
    for (y0, a), (y1, b) in zip(stops, stops[1:]):
        if y <= y1:
            return mix(a, b, max(0, (y-y0) / (y1-y0)))
    return rgba(stops[-1][1])


class Art:
    """Integer pixel primitives, all bounds inclusive."""

    def __init__(self, w, h):
        self.im = Image.new("RGBA", (w, h))
        self.pen = ImageDraw.Draw(self.im)

    def rect(self, c, *xy):
        self.pen.rectangle(xy, fill=rgba(c))

    def line(self, c, *xy, width=1):
        self.pen.line(xy, fill=rgba(c), width=width)

    def poly(self, c, *xy):
        self.pen.polygon(xy, fill=rgba(c))

    def oval(self, c, *xy):
        self.pen.ellipse(xy, fill=rgba(c))

    def dot(self, c, x, y):
        self.pen.point((x, y), fill=rgba(c))

    def place(self, im, x, y):
        self.im.alpha_composite(im, (x, y))


# Five-bit scanlines. Low bit is the rightmost pixel. Accents get a separate
# eighth scanline; descenders and the cedilla may use the ninth.
GLYPHS = {
    "A": "0e11111f111111", "B": "1e11111e11111e", "C": "0f10101010100f",
    "D": "1e11111111111e", "E": "1f10101e10101f", "F": "1f10101e101010",
    "G": "0f10101711110f", "H": "1111111f111111", "I": "0e04040404040e",
    "J": "0702020202120c", "K": "11121418141211", "L": "1010101010101f",
    "M": "111b1515111111", "N": "11191915131311", "O": "0e11111111110e",
    "P": "1e11111e101010", "Q": "0e11111115120d", "R": "1e11111e141211",
    "S": "0f10100e01011e", "T": "1f040404040404", "U": "1111111111110e",
    "V": "11111111110a04", "W": "1111111515150a", "X": "11110a040a1111",
    "Y": "11110a04040404", "Z": "1f01020408101f",
    "0": "0e11131519110e", "1": "040c040404040e", "2": "1e01010e10101f",
    "3": "1e01010e01011e", "4": "02060a121f0202", "5": "1f10101e01011e",
    "6": "0e10101e11110e", "7": "1f010102040808", "8": "0e11110e11110e",
    "9": "0e11110f01010e", "!": "04040404040004", "?": "0e110102040004",
    "#": "0a0a1f0a1f0a0a", "$": "040f140e051e04", "%": "19190204081313",
    "&": "0c12140815120d", "@": "0e11171517100e", "'": "04040800000000",
    '"': "0a0a0a00000000", "(": "02040808080402", ")": "08040202020408",
    "*": "000a041f040a00", "+": "0004041f040400", ",": "00000000000408",
    "-": "0000001f000000", ".": "00000000000c0c", "/": "01010204081010",
    ":": "000c0c000c0c00", ";": "00040400000408", "<": "01020408040201",
    "=": "00001f001f0000", ">": "10080402040810", "[": "0e08080808080e",
    "\\": "10100804020101", "]": "0e02020202020e", "^": "040a1100000000",
    "_": "0000000000001f", "`": "08040000000000", "{": "02040408040402",
    "|": "04040404040404", "}": "08040402040408", "~": "00000916000000",
    "¡": "04000404040404", "¿": "0400040810110e", "º": "06090906000f00",
    "ª": "06090f09000f00", "°": "06090906000000", "·": "00000004000000",
    "«": "00050912090500", "»": "00141209121400", "±": "00040e04000e00",
    "×": "00110a040a1100", "÷": "0004001f000400", "©": "0e11151415110e",
    "®": "0e11161516110e", "£": "0609081c08081f", "¥": "110a1f041f0404",
    "¢": "040e1414140e04", "¬": "0000001f010100", "´": "02040000000000",
    "¹": "040c040e000000", "²": "0e02040e000000", "³": "0e06020e000000",
    "Ø": "0f11131519111e", "Æ": "0f14141f141417", "ß": "0e111216111116",
    "Ð": "0e09091d09090e", "Þ": "101e11111e1010", "§": "0e100c1206010e",
    "µ": "00001111111916", "¶": "0f15150d050505", "¤": "00110e0a0e1100",
    "¦": "04040400040404", "¨": "0a000000000000", "¯": "1f000000000000",
    "¸": "00000000000408", "¼": "10111204111701", "½": "10111204131507",
    "¾": "18190204111701", "ð": "0a040a010f110e",
}


def font():
    sheet = Art(192, 72)
    marks = {"\u0300": (8,4), "\u0301": (2,4), "\u0302": (4,10),
             "\u0303": (13,18), "\u0308": (0,10), "\u030a": (6,6)}
    for code in range(256):
        ch = chr(code)
        if ch == "\xad":
            ch = "-"
        base = normalize("NFD", ch if ch in GLYPHS else ch.upper())
        rows = list(bytes.fromhex(GLYPHS.get(base[0], "")))
        if not rows:
            continue
        rows = [0] + rows + [0]
        if len(base) > 1:
            mark = base[1]
            if mark == "\u0327":
                rows[8] = 8
            else:
                # Leave daylight below the two-pixel accent without moving the baseline.
                rows = [*marks[mark], 0, rows[1], rows[2], rows[4], rows[6], rows[7], 0]
        x, y = code % 32 * 6, code // 32 * 9
        for j, row in enumerate(rows):
            for i in range(5):
                if row & (16 >> i):
                    sheet.dot("ffffff", x+i, y+j)
    return sheet.im


# Bespoke 20 x 34 racing capitals: clipped corners, broad stems, open counters.
LETTERS = {
    "D": [(0,0, 15,0, 19,4, 19,29, 15,33, 0,33),
          (7,7, 10,7, 12,9, 12,24, 10,26, 7,26)],
    "E": [(0,0, 19,0, 19,6, 7,6, 7,13, 16,13, 16,19, 7,19,
           7,26, 19,26, 19,33, 0,33)],
    "A": [(0,33, 0,5, 5,0, 19,0, 19,33, 13,33, 13,22, 7,22, 7,33),
          (7,15, 7,9, 9,7, 12,7, 12,15)],
    "T": [(0,0, 19,0, 19,6, 13,6, 13,33, 6,33, 6,6, 0,6)],
    "H": [(0,0, 6,0, 6,13, 13,13, 13,0, 19,0, 19,33, 13,33, 13,20,
           6,20, 6,33, 0,33)],
    "R": [(0,0, 15,0, 19,4, 19,16, 15,20, 19,33, 12,33, 8,21,
           7,21, 7,33, 0,33), (7,7, 11,7, 12,8, 12,13, 11,14, 7,14)],
    "C": [(5,0, 19,0, 19,10, 13,10, 13,7, 8,7, 7,8, 7,25, 8,26,
           13,26, 13,23, 19,23, 19,33, 5,33, 0,28, 0,5)],
}


def logo():
    plate = Art(240, 64)
    chrome = [(0,"fffdf1"), (5,"ffefbb"), (14,"fffbe1"), (15,"ffffff"),
              (16,"807092"), (18,"baa1a6"), (27,"ffdda0"), (33,"ffffec")]
    fire = [(0,"ffdf76"), (5,"ffa039"), (15,"ff531e"), (16,"db1731"),
            (20,"ae0932"), (28,"fa1736"), (33,"ff6333")]
    # Slim aerodynamic rules behind the type.
    plate.poly(INK, 0,51, 204,50, 226,54, 53,60)
    plate.poly("f01740", 1,51, 207,51, 219,53, 70,57)
    plate.poly("ffac37", 49,52, 205,52, 115,54)
    for j in range(3):
        x = 4+j*3
        plate.poly(INK, x,39-j*7, 42,38-j*7, 42,45-j*7)
        plate.line("ff4c29", x+4,40-j*7, 35,40-j*7)
    for x in (152, 178, 204):
        plate.poly(INK, x,10, x+4,5, x+32,5, x+28,10)
        plate.line("ff3137", x+4,7, x+30,7)

    masks = []
    for idx, ch in enumerate("DEATHRACE"):
        mask = Image.new("L", (240, 64))
        d = ImageDraw.Draw(mask)
        for contour, coords in enumerate(LETTERS[ch]):
            d.polygon([(15 + 22*idx + (33-y)//3 + x, y+10)
                       for x, y in zip(coords[::2], coords[1::2])],
                      fill=0 if contour else 255)
        masks.append(mask)
    for mask in masks:
        for x in range(-2, 3):
            for y in range(-2, 7):
                plate.im.paste(rgba(INK), (x, y), mask)
    for idx, mask in enumerate(masks):
        shade = Art(240, 64)
        for j in range(34):
            shade.line(ramp(chrome if idx < 5 else fire, j), 0,j+10,239,j+10)
        plate.im.paste(rgba("574263" if idx < 5 else "790729"), (0, 3), mask)
        plate.im.paste(shade.im, (0, 0), mask)
        edge = ImageChops.subtract(mask, ImageChops.offset(mask, 1, 1))
        plate.im.paste(rgba("fffefa" if idx < 5 else "ffe078"), (0, 0), edge)
    for x, y in ((41,10), (106,26), (221,10), (84,43)):
        plate.line("fff9ce", x-5,y, x+5,y)
        plate.line("fff9ce", x,y-4, x,y+4)
        plate.rect("ffffff", x-1,y-1,x+1,y+1)
    return plate.im


def palm(a, x, y, h, direction=1, colors=("211337","361743","623052")):
    """Leaning palm; individual torn leaflets follow parabolic fronds."""
    rng = Random(x*199+y)
    dark, mid, tip = colors
    u = h/40
    def point(dx,dy):
        return x+round(dx*u*direction), y+round(dy*u)
    a.poly(dark,*point(-6,0),*point(-2,0),*point(-1,-18),*point(1,-30),
           *point(-1,-30),*point(-4,-18))
    a.line(mid,*point(-2,0),*point(-1,-18),*point(1,-30))
    for j in range(3,26,4):
        a.line(tip,*point(-3+j/7,-j),*point(-2+j/8,-j-1))
    for dx,dy,bow in ((-5,-8,2),(5,-9,1),(-14,-4,4),(14,-3,5),
                      (-15,4,5),(13,6,6),(-8,10,5),(5,9,3)):
        prev = point(0,-30)
        for j in range(1,17):
            f = j/16
            px = dx*f
            py = -30+dy*f-bow*4*f*(1-f)
            curl = sin(f*pi)*rng.uniform(2,5)
            end = point(px,py)
            a.poly(dark,*prev,*end,*point(px+dx*.1,py+curl))
            if j%3:
                a.line(mid,*end,*point(px+dx*.09,py+curl*.64))
            a.line(tip if j<9 else mid,*prev,*end)
            prev = end


def prop(kind):
    a = Art(32,40)
    if kind == 0:
        palm(a,16,38,38,colors=("153136","287053","76c759"))
        a.rect("875131",11,35,13,38)
        a.line("ffbe55",14,32,14,38)
    elif kind == 1:
        for x,top,bottom in ((5,16,26),(21,11,22),(12,4,37)):
            if x!=12:
                a.rect("103038",x if x<12 else 16,bottom-6,16 if x<12 else x+6,bottom)
                a.rect("38964b",x+1 if x<12 else 16,bottom-5,16 if x<12 else x+5,bottom-1)
            a.rect("103038",x,top+2,x+6,bottom)
            a.rect("103038",x+1,top,x+5,top+2)
            a.rect("288450",x+1,top+2,x+5,bottom-1)
            a.rect("80bd3b",x+1,top+2,x+3,bottom-2)
            a.line("d6df59",x+2,top+1,x+2,bottom-4)
            for y in range(top+4,bottom,4):
                a.dot("fff88d",x+4,y)
        a.rect("f63543",14,3,17,5)
        a.line("ff9146",15,2,16,2)
    elif kind == 2:
        for x,y,base,lit in ((6,3,"225477","52b0bd"),(2,18,"ab3828","fd8f39")):
            a.rect(INK,x,y,x+24,y+17)
            a.rect(base,x+1,y+1,x+23,y+15)
            a.rect(lit,x+1,y+1,x+22,y+4)
            for col in range(x+3,x+23,4):
                a.line(INK,col,y+6,col,y+14)
                a.line(lit,col+1,y+6,col+1,y+13)
            a.rect("fbe4a0",x+3,y+7,x+8,y+10)
            a.line(base,x+4,y+8,x+6,y+8)
    elif kind == 3:
        a.rect("54354b",13,27,18,39)
        for x,y,w in ((16,14,15),(16,7,12),(16,1,9)):
            a.poly("122846",x,y,x+w,y+19,x+4,y+17,x,y+20,x-w,y+18)
            a.poly("39728d",x,y,x+w-2,y+16,x+1,y+14,x-3,y+17,x-w+2,y+16)
            a.poly("92ccd8",x,y,x+w-3,y+13,x+3,y+11,x,y+15,x-4,y+12,x-w+2,y+15)
            a.poly("fffbed",x,y,x+3,y+10,x-2,y+9,x-5,y+12,x-w+3,y+13)
    elif kind == 4:
        for x in (7,22):
            a.rect(INK,x,23,x+2,37)
            a.line("99a8ab",x,25,x,36)
        a.rect(INK,1,8,30,26)
        a.rect("fab92c",2,9,29,24)
        a.line("fff78e",2,9,29,9)
        for x in (4,16):
            a.poly(INK,x,11,x+5,11,x+10,17,x+5,22,x,22,x+5,17)
    elif kind == 5:
        a.rect(INK,8,7,11,37)
        a.line("7e7393",9,7,9,35)
        a.rect(INK,7,32,12,38)
        a.poly(INK,8,7,14,2,24,2,28,8,10,8)
        a.line("8791ae",9,7,14,3,24,3)
        a.rect("ffad40",16,7,26,10)
        a.rect("fffcc0",17,7,25,9)
    else:
        a.rect(INK,7,29,24,34)
        a.rect("ce3927",8,30,23,32)
        a.poly(INK,8,30,14,11,17,11,23,30)
        a.poly("f7551f",10,29,15,12,16,12,21,29)
        a.poly("ffad39",11,28,15,13,15,28)
        for y,w in ((18,2),(25,4)):
            a.rect("fff2ca",15-w,y,16+w,y+2)
    return a.im


def landscape(horizon=101, height=180):
    rng = Random(7087)
    a = Art(480, height)
    h, sx = horizon, 349
    sy = h-47
    sky = [(0,"211444"), (h*.24,"732768"), (h*.48,"e54472"),
           (h*.73,"ff7847"), (h,"ffdb67")]
    sun = [(-46,"fffcc0"), (-27,"fff58c"), (-5,"ffbf40"),
           (18,"ff6e37"), (46,"ff1f52")]
    for y in range(h+1):
        base = ramp(sky,y)
        a.line(base,0,y,479,y)
        for r in range(165,43,-6):
            span = r*r-(sy-y)**2
            if span > 0:
                dx = round(span**.5)
                a.line(mix(base,"ff913f",.54*(1-r/166)),sx-dx,y,sx+dx,y)
    for _ in range(80):
        x, y = rng.randrange(480), rng.randrange(max(1,h-56))
        if abs(x-sx)>55:
            a.dot(mix(ramp(sky,y),"ffe0af",rng.uniform(.18,.88)),x,y)
    for x,y in ((88,19),(234,11),(425,26),(138,32)):
        a.line("eb8a99",x-2,y,x+2,y)
        a.line("ffa897",x,y-2,x,y+2)
        a.dot("fffee3",x,y)
    # Narrow parallel cloudbanks with warm reflected undersides.
    for _ in range(34):
        x = rng.randrange(-50,480)
        y = h-rng.randrange(21,93)
        w = rng.randint(24,112)
        tint = mix(ramp(sky,y),"f66380",.38)
        if rng.random()<.5:
            tint = mix(ramp(sky,y),"692068",.34)
        a.poly(tint,x,y,x+w//2,y-rng.randrange(1,4),x+w,y,x+w//3,y+1)
        a.line(mix(tint,"ffbc65",.42),x+5,y+1,x+w//2,y+1)
    for j in range(-46,47):
        if j in (-4, 3, 9,10, 15,16, 21,22,23, 28,29,30,31, 35,36,37,38,39):
            continue
        width = round((46**2-j*j)**.5)
        a.line(ramp(sun,j),sx-width,sy+j,sx+width,sy+j)
    for x,y,w in ((275,sy+4,50),(369,sy+15,52),(283,sy+20,36)):
        a.poly("ff9750",x,y,x+w,y,x+w//2,y+1)

    # Three receding ridges with triangular facets and sun-facing rims.
    ridges = [
        ("d34a69","ff9057", [(0,40),(52,51),(96,28),(155,57),(170,51),
         (199,54),(265,27),(294,33),(330,16),(358,11),(394,32),(410,28),(473,60),(490,51)]),
        ("8f3268","ed6065", [(0,51),(38,32),(95,46),(145,28),(179,31),
         (213,22),(251,37),(278,22),(300,26),(343,6),(376,14),(410,37),(427,34),(466,55),(482,44)]),
        ("40205a","a83765", [(0,36),(20,32),(64,39),(119,16),(153,22),
         (194,11),(236,23),(273,12),(303,16),(326,6),(352,3),(393,14),(438,32),(458,28),(482,38)]),
    ]
    for dark,lit,peaks in ridges:
        for (x0,y0),(x1,y1) in zip(peaks,peaks[1:]):
            path = [(x0,h-y0)]
            for x in range(x0+3,x1,3):
                t=(x-x0)/(x1-x0)
                path.append((x, h-round(y0*(1-t)+y1*t)+rng.randint(-2,2)))
            path.append((x1,h-y1))
            a.pen.polygon(path+[(x1,h),(x0,h)], fill=rgba(dark))
            if (x0<sx) == (y0>y1):
                for k in range(0,len(path)-1,2):
                    x,y = path[k]
                    a.poly(mix(dark,lit,rng.uniform(.25,.75)),x,y,*path[k+1],
                           x+rng.randrange(-8,9), min(h,y+rng.randrange(4,17)))
                a.pen.line(path,fill=rgba(lit))
    for _ in range(84):
        x = rng.randrange(480)
        tower = rng.randint(3,18) if abs(sx-x)>21 else rng.randint(2,6)
        w = rng.randint(2,8)
        y = h-tower
        a.rect("291744",x,y,x+w,h)
        if tower>14:
            a.line("291744",x+1,y,x+1,y-5)
            a.dot("ffa349",x+1,y-5)
        for j in range(0,tower-1,3):
            a.line(rng.choice(("fe6048","ffaa49","a03a61")),x+1,y+j+1,x+w-1,y+j+1)
    for x,dy,d in ((-4,67,1),(38,103,1),(73,55,-1),(123,41,1),(199,37,1),
                   (260,23,-1),(395,23,-1),(414,44,1),(451,86,-1),(482,55,1)):
        palm(a,x,h+1,dy,d)

    # Asphalt, reflected light, lane marks and a guardrail in one-point perspective.
    road = [(0,"fc7155"),(5,"974064"),(13,"562958"),(30,"301b4b"),
            (58,"1c1636"),(87,"0e0d23")]
    for y in range(h,height):
        a.line(ramp(road,y-h),0,y,479,y)
    for _ in range(420):
        depth = rng.randrange(1,height-h)
        x = rng.randrange(-65,480)
        length = rng.randint(3,depth+6)
        c = mix(ramp(road,depth),rng.choice(("0f092c","f82a5c","ac3876")),rng.uniform(.05,.27))
        a.line(c,x,h+depth,x+length,h+depth)
    for slope,shade in ((-8,"f9564c"),(6,"ff9f4b"),(5.6,"ff5276"),(3.9,"813155"),
                        (-3,"673158"),(1.28,"ef4a5d"),(1.18,"fe8849"),(-.67,"903153")):
        a.line(shade,sx,h,sx+round(slope*220),h+220)
    for k in (0,1,2,3,4):
        z0,z1 = ((2,3),(5,7),(10,15),(23,36),(56,93))[k]
        for m in (-4.9,1.72):
            a.poly("ffcc89" if k<3 else "ff795b",sx+int(m*z0),h+z0,
                   sx+int((m+.36)*z0),h+z0,sx+int((m+.36)*z1),h+z1,sx+int(m*z1),h+z1)
    for x in (368,376,387,401,422,450,475):
        z=x-sx
        a.rect("201334",x,h-z//15,x+z//24,h+z//6)
        a.line("ff654c",x,h-z//15,x,h+z//6)
    a.poly("261842",358,h,479,h-8,479,h+7)
    a.line("f85d49",358,h,479,h-8)
    a.line("c03760",358,h,479,h+4)
    for x in (380,406,449):
        a.line("ffe76d",x,h-(x-sx)//18,x+3,h-(x-sx)//18)
    return a.im


def wheel(a,x,y,rx,ry):
    """Foreshortened alloy wheel with a deep dish rim and ten spokes."""
    def pos(theta,scale):
        return x+round(rx*scale*cos(theta)),y+round(ry*scale*sin(theta))

    for scale,c in ((1,INK),(.93,"211b35"),(.83,"0b0b1e"),(.71,"605077"),
                    (.66,"ffe4a2"),(.59,"c77755"),(.53,"502739"),(.46,INK)):
        w,h = round(rx*scale),round(ry*scale)
        a.oval(c,x-w,y-h,x+w,y+h)
    for i in range(10):
        t = i*pi/5+.08
        a.poly("ec9550",*pos(t,.1),*pos(t-.2,.51),*pos(t+.07,.51))
        a.line("ffe68c",*pos(t,.13),*pos(t+.06,.51))
    a.oval("783647",x-3,y-4,x+3,y+4)
    a.oval("f6b85d",x-2,y-3,x+2,y+2)
    a.line("ffe3a0",x-1,y-2,x+1,y-2)
    a.dot(INK,x,y)
    a.line("ffe6bd",*pos(3.75,.68),*pos(4.25,.69),*pos(4.8,.7))
    a.line("aa5266",*pos(2.0,.68),*pos(2.6,.68))


def coupe():
    a = Art(480,180)
    p,l = a.poly,a.line
    night,plum,red,flame,gold = "0a091c","520d34","d60c31","ff3826","ffb548"
    p(night, 5,145,153,172,216,168,347,130,290,121,114,122)
    p("771436",0,145,169,166,36,154)
    p("f6203c",0,147,123,160,32,153)
    for x,y,w,h in ((44,112,44,36),(165,110,50,55),(275,95,29,40)):
        a.oval(night,x,y,x+w,y+h)
        a.rect(night,x+4,y+7,x+w-3,y+h-6)
    wheel(a,214,137,19,28)
    wheel(a,304,116,12,19)

    # Roof, rear glass with venetian slats, tinted side windows and door mirror.
    p(night,45,85,103,57,124,52,160,50,233,54,244,57,286,81,303,84,193,115)
    p(flame,49,85,106,57,126,53,166,52,232,55,244,58,281,80,195,98)
    p(gold,110,57,130,53,167,52,236,56,194,58)
    l("fff8a9",128,53,167,52,229,55)
    p("fc7240",112,56,129,53,195,57,166,59)
    p(night,65,83,111,58,188,61,169,92)
    p("623058",74,80,113,59,185,62,169,89)
    p("a73962",113,59,180,62,165,65,96,69)
    p("fd7256",113,59,146,61,103,65)
    for j in range(5):
        x0,y0,x1,y1=104-j*9,63+j*4,183-j*3,66+j*5
        p(night,x0,y0,x1,y1,x1-2,y1+3,x0-6,y0+3)
        l("936186",x0,y0,x1,y1)
    p(red,166,93,192,59,206,57,197,87)
    p("ff7642",174,92,194,60,204,58,183,88)
    l("ffda64",179,89,196,61,207,58)
    p(night,190,89,205,60,232,57,242,60,280,82)
    p("352247",194,86,207,62,232,59,241,62,273,81)
    p("75325d",210,62,231,59,242,62,267,78,242,71,222,69)
    p("fb6455",226,60,234,60,242,63,268,80,255,76)
    p("ffd06c",237,61,242,63,262,77)
    p("16142e",197,85,209,70,226,67,242,69,245,80)
    p(night,216,86,225,60,230,60,224,85)
    l("f9985c",226,61,219,84)
    l("f41237",193,87,277,81)
    p(night,254,83,259,77,272,75,275,78,273,84,264,85,262,88)
    p(flame,257,81,261,77,272,76,273,79)
    l("ffed8a",261,77,271,76)

    # Strong continuous shoulder, broken only by the two wheel arches.
    p(night,31,92,47,84,85,82,178,89,279,80,315,86,328,93,329,113,
      326,123,317,126,315,107,311,99,304,96,297,98,292,106,288,124,
      287,133,234,149,232,126,228,116,220,109,210,110,202,117,195,132,
      193,151,178,157,42,137,34,129)
    p("ad082f",175,100,281,81,314,87,326,93,327,113,324,121,319,122,
      317,106,311,97,304,95,297,97,291,105,286,129,236,145,233,124,
      229,114,220,107,211,108,201,115,193,131,191,150,181,153)
    p(flame,178,97,279,81,313,87,326,93,327,101,315,99,310,95,303,94,
      296,97,289,104,236,114,224,106,215,104,195,114,178,114)
    p("ff6b35",180,96,254,86,280,81,314,87,321,91,265,92,220,99,186,105)
    p(gold,207,93,280,81,310,87,280,85,248,91)
    l("fff9a3",247,87,281,81,302,85)
    l("ffbe47",185,104,219,96,268,91,315,90)
    p(red,185,110,212,100,252,96,231,102,196,114)
    l("73082e",186,118,202,113,210,108,219,107,230,111)
    l("ff6b35",193,133,198,119,205,110,214,106,222,106,230,111,235,120)
    l("ffbf62",197,119,205,110,214,106,221,106)
    l("ffcc61",289,106,296,97,303,94,311,96)
    p(plum,235,122,288,109,286,128,236,143)
    p(night,235,108,280,101,274,119,239,133)
    for j in range(5):
        l(flame,236+j,109+5*j,280-j,101+4*j)
        l("8d0c31",236+j,110+5*j,280-j,102+4*j)
    l("ffc65d",233,108,281,100)
    l(plum,269,85,281,93,285,102,282,126,247,137,240,130)
    l(plum,223,86,225,100,229,107)
    l(night,229,96,240,94,239,96,230,97)
    l(gold,230,95,239,94)
    p(flame,234,142,287,126,286,131,235,146)
    l("ffa343",235,142,286,126)
    a.rect(night,319,102,327,107)
    a.rect("ff822d",320,102,326,104)
    l("fff6a7",320,102,325,102)
    l(flame,319,119,326,117)

    # Rear fascia, tail-light lattice, plate recess, valance and twin exhausts.
    p(red,33,94,48,85,83,83,178,90,209,91,186,105,184,149,175,154,41,135,34,126)
    p("ff6235",33,94,52,84,82,82,171,89,210,90,186,105)
    p("ffb14a",55,85,79,82,176,89,206,90,180,95)
    for x in (88,111):
        p("fff4c0",x,94,x+26,85,x+41,86,x+15,96)
    p(plum,35,106,188,118,184,149,176,154,41,135,34,126)
    p(night,35,98,186,110,184,132,37,116)
    p("4b1133",40,102,181,113,179,129,40,115)
    for start,end in ((40,88),(124,180)):
        for j in range(3):
            yy = 98+4*j
            for x in range(start,end,9):
                x2=min(x+7,end)
                y1,y2=yy+x//12,yy+x2//12
                p("f61a3c",x,y1,x2,y2,x2,y2+2,x,y1+2)
                l("fff092" if j==0 else "ff6442",x,y1,x2,y2)
    p(night,89,105,124,108,124,124,89,121)
    p("cab385",96,110,117,112,117,121,96,119)
    l("fff8c3",96,110,117,112)
    for x in range(99,116,3):
        l("664056",x,113+(x-99)//9,x,116+(x-99)//9)
    p(red,36,117,182,133,196,126,191,138,181,145,39,127)
    p(flame,37,117,183,133,194,128,182,137,38,121)
    l("ffab50",38,117,181,133)
    p("840831",40,127,181,144,193,136,190,147,176,153,44,134)
    p(night,54,129,162,143,156,151,57,137)
    for x in range(84,137,10):
        l("543054",x,135+(x-84)//8,x-2,140+(x-84)//8)
    for x,y in ((55,133),(67,135),(142,145),(155,147)):
        a.oval("b77377",x,y-4,x+11,y+4)
        a.oval(night,x+1,y-2,x+9,y+3)
        l("ffe6ac",x+2,y-3,x+8,y-3)
    # Raised wing and ivory racing bands.
    for x,y in ((53,88),(158,96)):
        p(night,x,y,x+8,y,x+6,y+9,x-2,y+9)
    p(night,26,84,39,80,191,91,200,94,186,102,28,90)
    p(red,26,84,39,80,193,92,186,98)
    p(flame,27,84,40,80,192,92,180,95)
    l("ffcb69",39,80,190,92)
    for x in (87,108):
        p("fff9d5",x,88,x+10,84,x+24,85,x+14,89)
        p("f7b278",x,88,x+14,89,x+14,92,x,91)
    l("ff6b33",28,89,185,101,198,94)
    l("ffbb6e",32,95,185,107,200,100)
    return a.im


def installer(title, car):
    small_car = car.crop((22,47,333,176))
    shrink = Image.Resampling.LANCZOS
    portrait = Art(164,314)
    portrait.place(landscape(176,314),-267,0)
    palm(portrait,6,178,95)
    palm(portrait,153,178,61,-1)
    portrait.place(title.resize((158,42),shrink),3,31)
    portrait.place(small_car.resize((160,67),shrink),2,153)
    for i in range(-1,12):
        for j in range(3):
            if (i+j)%2:
                x,y=i*16-j*5,282+j*8
                portrait.poly(("51204b","962249","ff4737")[j],x,y,x+15,y,x+10,y+7,x-5,y+7)
    portrait.im.convert("RGB").save(OUT/"welcome.bmp")

    header = Art(150,57)
    header.place(landscape().crop((0,0,450,171)).resize((150,57),shrink),0,0)
    header.place(title.resize((110,30),shrink),0,12)
    header.im.convert("RGB").save(OUT/"header.bmp")

    icon = Art(256,256)
    view = landscape(104,171).crop((264,0,435,171))
    icon.place(view.resize((256,256),NEAREST),0,0)
    palm(icon,22,159,137)
    palm(icon,238,159,107,-1)
    icon.place(small_car.resize((244,101),shrink),6,122)
    mask = Image.new("L",(256,256))
    ImageDraw.Draw(mask).rounded_rectangle((0,0,255,255),radius=46,fill=255)
    icon.pen.rounded_rectangle((0,0,255,255),radius=46,outline=rgba(INK),width=6)
    icon.pen.rounded_rectangle((6,6,249,249),radius=40,outline=rgba("ff9149"),width=2)
    large = Image.new("RGBA",icon.im.size)
    large.paste(icon.im,(0,0),mask)
    large.save(OUT/"icon.png")
    large.save(OUT/"icon.ico", sizes=[(s,s) for s in (16,24,32,48,64,96,128,256)])


def track_details(atlas):
    atlas.place(ImageOps.mirror(prop(4)), 224, 48)
    # Two translucent, dithered headlight beams, fading towards the horizon.
    beams = Art(64, 96)
    for y in range(96):
        radius = 24 - y * 22 // 96
        for x in range(64):
            delta = abs(abs(x - 32) - (10 - y * 4 // 96))
            intensity = max(0, 1 - delta / radius) * (y / 96) ** 0.7
            alpha = int(intensity * 12 + (x + y) % 2 * 0.5) * 12
            beams.dot((255, 243, 169, alpha), x, y)
    atlas.place(beams.im, 192, 384)
    rng = Random(802)
    for i, (shadow, light) in enumerate([
        ("348847", "b8e363"), ("a04a38", "ffaf62"),
        ("454659", "8a8796"), ("173550", "5e91ad")
    ]):
        tile = Art(32, 24)
        for _ in range(20):
            x, y = rng.randrange(2, 29), rng.randrange(2, 22)
            tile.line(shadow, x-1, y, x+1, y)
            tile.line(light, x, y-1, x+1, y-1)
            if i == 0:
                tile.dot(rng.choice(["fff893", "f56f4c", "fffadb"]), x, y-2)
        atlas.place(tile.im, 256 + i * 32, 128)
    # Thin double tire tracks curve across a lane, never an obstacle.
    rubber = Art(64, 32)
    for y in range(32):
        for x in [14, 28]:
            dx = x + round((31-y)**2 / 63)
            rubber.line((17, 16, 33, 60), dx, y, dx+2, y)
    atlas.place(rubber.im, 192, 480)


def main():
    OUT.mkdir(parents=True,exist_ok=True)
    title = logo()
    car = coupe()
    atlas = Art(512,512)
    garage.paint(atlas)
    scenery.paint(atlas)
    track_details(atlas)
    for i in range(7):
        atlas.place(prop(i),i*32,48)
    atlas.place(title,0,88)
    atlas.place(landscape(),0,152)
    atlas.place(car,0,152)
    atlas.place(font(),0,384)
    atlas.im.save(OUT/"atlas.png")
    installer(title,car)


if __name__ == "__main__":
    main()
