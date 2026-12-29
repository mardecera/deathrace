"""Original top-down pixel art for the garage and its animation strip."""

from math import cos, pi, sin

from PIL import Image, ImageFilter


INK = "100d26"
CELL = (32, 48)

# Each body is a 20 x 34 stencil. The five paint values run from the
# sill to the sunlit edge. Glass, rubber, chrome and lamps share a palette.
TRIM = {
    "#": INK, "t": "302a47", "T": "837e9a", "M": "c2cee0",
    "0": "192041", "1": "24446b", "2": "397dad", "3": "68cbe0", "4": "c2ffff",
    "W": "fffbe1", "w": "ffc988", "A": "ff8c32", "R": "ff3143", "r": "9f0b35",
}
PAINT = (
    ("700a32", "be1032", "fa2335", "ff6344", "ffb872"),
    ("142468", "174aaf", "2388ed", "52c8ff", "b8faff"),
    ("83534f", "bc805e", "e6b886", "ffe4b0", "fffbd6"),
    ("963115", "e4710f", "ffb70c", "ffe541", "ffffac"),
)

# Red GT: twin ivory bands, flared arches and a full-width raised wing.
GT = """
.....##########.....
...##hhWWppWWhh##...
..#hlplWWppWWpllh#..
..#WWWsWWppWWsWWW#..
.#lwwplWWppWWplwws#.
.#hplppWWppWWpplpp#.
##lpddpWWppWWpddps##
#thp#spWWppWWps#psT#
#ThplplwwppwwplppsT#
#tlppsd######dspps##
##lp#4333332221#ps##
.#h#332223221110#s#.
#l#03222332111000#p#
##l#122332111000#s##
.#l0#1222111000#0s#.
.#l1#0########0#0s#.
.#l2#hhWWllWWhl#1s#.
.#l2#lpWWppWWps#1s#.
.#l1#lpWWppWWps#0s#.
.#l1#lpWWppWWps#0s#.
.#p0#lpWWppWWps#0d#.
.#p#0slwwppwwps0#d#.
##l#1##########0#s##
#th#123222111100#sT#
#Thp#1222111000#psT#
#tlps#01111000#sps##
##lppd########dpps##
#d################d#
#lhhhhhWWllWWlllllp#
#pssssswwsswwsssssd#
.##################.
.#ARRR#tMMMMt#RRRA#.
..#rrr########rrr#..
...##MT######TM##...
"""

# Notchback with narrow pillars, a sunroof and a chrome bumper.
SEDAN = """
...##############...
..#MMWWMMMMMMMMMM#..
..#AWWW#t##t#WWWA#..
..#lwwpllllllpsws#..
..#hlplpppppppsps#..
.##hlplpppppppsps##.
.#tlplpppppppppspT#.
.#TlplppppppppspsT#.
.#tlplppppppppsps##.
.##lp##########ps##.
..#l#4433332222#s#..
.#l#032223321110#p#.
#hl#122233211100#ps#
##l1#2233211100#0s##
..#2#0111100000#1#..
..#2#hhhhlllllp#1#..
..#1#lpppppppps#1#..
..#1#l#222111#s#0#..
..###l#111000#s###..
..#1#l########s#1#..
..#2#lpppppppps#1#..
..#1#lpppppppps#0#..
..#0#lpppppppps#0#..
.##0#pssssssssd#0##.
.#tl#0332222110#sT#.
.#Tl#1222211100#sT#.
.#tl#2221111000#s##.
.##lp##########ps##.
..#lhhhhhllllllps#..
..#lpppppppppppps#..
..#pssssssssssssd#..
..#ARRR#MMMM#RRRA#..
..#MMMMMttttMMMMM#..
...##############...
"""

# Panel van: short bonnet, tall split doors and pressed roof channels.
VAN = """
...##############...
..#MMWMMMMMMMMMMM#..
.#AWWW#tttttt#WWWA#.
.#hlwllllllllllwwp#.
.#hllpppppppppppps#.
##l##############s##
#tl#444333332222#sT#
#Tl#333222322111#sT#
#tl#222233211100#s##
#ll#122332111000#sp#
##l#011110000000#s##
.#2##############1#.
.#2lhhhhhhhhhhhls1#.
.#1lhllllllllllps0#.
.#0lhllllllllllps0#.
.##lhplhlhlhlplps##.
.#llhplhlhlhlplpss#.
.#llhplhlhlhlplpss#.
.#llhplhlhlhlplpss#.
.#plhplhlhlhlplpsd#.
.#plhplhlhlhlplpsd#.
.#plhplhlhlhlplpsd#.
.#plhplhlhlhlplpsd#.
##plhplhlhlhlplpsd##
#tplhplhlhlhlplpsdT#
#TplhplhlhlhlplpsdT#
#tplhplhlhlhlplpsd##
##pllpplplplpplpsd##
.#pllllllllllllpsd#.
.#psssssssssssssdd#.
.#R#32211##22110#R#.
.#R#11000##11000#R#.
.#A#####MMMM#####A#.
..################..
"""

# Wedge: recessed lamps, a forward canopy and black engine louvers.
WEDGE = """
......########......
....##hhhhhhhh##....
...#hllllllllllp#...
..#hlppppppppppps#..
..#WWWhlppppllWWW#..
.#lwwwplpppplswwws#.
.#hlppppppppppppps#.
##hpl##########pss##
#Tl#443333322211#sT#
#tl#332223321110#s##
##l#222233211000#s##
#hl0#2233211100#0pp#
##l1#1222110000#0s##
.#l2#0111000000#1s#.
.#l2#hhhhlllllp#1s#.
.#l1#lpppppppps#0s#.
.#l1#lpppppppps#0s#.
.#p0#lpppppppps#0d#.
.#p#0lpppppppps0#d#.
.#l#1##########0#s#.
##l#01222211110#0s##
#llp#111110000#ppsd#
#hp#t##########t#ps#
#lp#02211110000#pps#
#lp##############ps#
#Tl#111110000000#sT#
#tl##############sT#
##l#110000000000#s##
#hl##############ps#
#llllllllllllllllps#
#pssssssssssssssssd#
.##RRAR#MMMM#RARR##.
..#rrrr######rrrr#..
...##MT######TM##...
"""


def _body(canvas, kind):
    a = canvas(*CELL)
    palette = {**TRIM, **dict(zip("dsplh", PAINT[kind]))}
    for y, row in enumerate((GT, SEDAN, VAN, WEDGE)[kind].split(), 7):
        for x, pixel in enumerate(row, 6):
            if pixel != ".":
                a.dot(palette[pixel], x, y)
    return a.im


def _truck(canvas):
    a = canvas(*CELL)
    # Cab, wing mirrors and visible chassis in the articulation gap.
    a.rect(INK, 8, 0, 23, 47)
    a.rect(INK, 5, 2, 26, 13)
    a.rect(INK, 6, 1, 25, 14)
    a.rect("a34136", 6, 2, 25, 12)
    a.rect("ff793d", 7, 1, 24, 11)
    a.rect("ffbf56", 8, 1, 23, 2)
    a.rect(INK, 7, 3, 24, 9)
    a.rect("23456c", 8, 4, 23, 8)
    a.poly("3d85ad", 8, 4, 21, 4, 17, 7, 8, 7)
    a.line("93eff8", 8, 4, 20, 4)
    a.line("65bed9", 14, 5, 11, 8, width=2)
    a.line(INK, 16, 4, 16, 8)
    a.rect("ffac45", 8, 10, 23, 12)
    a.line("ffea91", 8, 10, 21, 10)
    for x in (7, 21):
        a.rect("fffecf", x, 1, x + 3, 2)
        a.line("bbb2c4", x, 14, x + 3, 14)
    for x in (4, 25):
        a.rect(INK, x, 5, x + 2, 8)
        a.line("ff913c", x + 1, 5, x + 1, 7)
    # Corrugated trailer with corner castings, tandem axles and rear tape.
    a.rect(INK, 5, 16, 26, 45)
    a.rect("514a79", 6, 17, 25, 44)
    a.rect("ada6ca", 6, 17, 24, 42)
    a.line("fff7de", 6, 42, 6, 17, 24, 17)
    for x in range(8, 24, 3):
        a.line("e5dbed", x, 19, x, 40)
        a.line("7e78a6", x + 1, 19, x + 1, 40)
    for x in (4, 27):
        for y in (19, 33, 39):
            a.line(INK, x, y, x, y + 4)
            a.line("656383", x, y + 1, x, y + 2)
    for x in range(7, 25, 4):
        a.line("ffac32", x, 44, x + 1, 43)
    for x in (8, 20):
        a.line("ff3048", x, 46, x + 3, 46)
        a.dot("ffc665", x, 46)
    return a.im


def _shadow(canvas, body):
    # Keep the silhouette crisp; only soften the offset alpha mask.
    a = canvas(*CELL)
    alpha = body.getchannel("A").filter(ImageFilter.GaussianBlur(1.1))
    a.im.paste((9, 5, 26, 154), (1, 2, 32, 48), alpha.crop((0, 0, 31, 46)))
    a.place(body, 0, 0)
    return a.im


def _braking(canvas, player):
    a = canvas(*CELL)
    for x in (10, 21):
        for r, opacity in ((7, 33), (5, 87), (3, 156)):
            a.oval((255, 14, 38, opacity), x-r, 39-r, x+r, 39+r)
    a.place(player, 0, 0)
    for x in (10, 21):
        a.rect("ff2034", x-2, 38, x+2, 39)
        a.line("fff8a5", x-1, 38, x+1, 38)
        a.line("ff8857", x-1, 39, x+1, 39)
    a.line("ff4040", 14, 37, 17, 37)
    return a.im


def _fuel(canvas, frame):
    a = canvas(*CELL)
    pulse = (0, 1, 2, 1)[frame]
    for r, opacity in ((13+pulse, 32+18*pulse), (12+pulse, 70+22*pulse)):
        a.oval((27, 255, 153, opacity), 16-r, 24-r, 15+r, 23+r)
    a.oval("003435", 4, 12, 27, 35)
    a.oval(("17de8d", "46ffa2", "bfffaa")[pulse], 5, 13, 26, 34)
    a.oval("086254", 7, 15, 24, 32)
    a.oval("073746", 8, 16, 23, 31)
    # Ridged cap, cut-out handle and an enamel lightning badge.
    a.rect(INK, 10, 14, 14, 18)
    a.rect("ffbf4e", 11, 15, 13, 16)
    a.rect(INK, 16, 14, 21, 18)
    a.line("ff8352", 17, 15, 20, 15, 20, 17)
    a.rect(INK, 9, 17, 22, 32)
    a.rect("ac1432", 10, 18, 21, 31)
    a.rect("ff482c", 10, 18, 20, 29)
    a.line("ffab41", 10, 28, 10, 18, 19, 18)
    a.poly("9e1130", 15, 19, 20, 19, 18, 23, 21, 23, 13, 31, 14, 26, 11, 26)
    a.poly("fff88b", 15, 19, 19, 19, 16, 23, 19, 23, 13, 30, 15, 25, 12, 25)
    a.line("ffffff", 16, 19, 18, 19)
    x, y = ((6, 16), (10, 13), (23, 15), (25, 30))[frame]
    r = 1 + pulse
    a.line("f4ffda", x-r, y, x+r, y)
    a.line("f4ffda", x, y-r, x, y+r)
    return a.im


def _impact(canvas, frame):
    a = canvas(*CELL)
    # Staggered spark trajectories, from a white flash to isolated embers.
    for i in range(16):
        angle = i*pi/8 + .15
        dx, dy = cos(angle), 1.42*sin(angle)
        reach = (8, 11, 13, 14)[frame] - i*3 % 5
        start = max(0, reach - (8, 6, 4, 1)[frame])
        x, y = 16 + round(dx*reach), 24 + round(dy*reach)
        a.line("ff531c", 16+round(dx*start), 24+round(dy*start), x, y)
        a.dot("fff9a2" if frame < 3 else "ffad37", x, y)
    if frame == 0:
        a.poly("fffce6", 16, 10, 18, 21, 26, 24, 18, 26, 15, 37, 13, 26, 5, 23, 13, 21)
    else:
        for i, (x, y) in enumerate(((10, 25), (21, 23), (15, 26))):
            y -= (frame-1)*(2+i)
            r = (0, 5, 4, 2)[frame]
            a.oval("e92327", x-r, y-r, x+r, y+r)
            a.poly("ff7622", x-r+1, y, x-1, y-2*r-i, x+1, y-r+1,
                   x+r, y-r-2, x+r-1, y+1, x, y+r-1)
            a.oval("ffea53", x-r//2, y-r//2, x+r//2, y+r//2)
            a.dot("fffedd", x, y)
    return a.im


def _smoke(canvas, frame):
    a = canvas(*CELL)
    # Two overlapping generations per tyre keep the loop continuous.
    for side in (-1, 1):
        for age in (frame + 4, frame):
            x = 16 + side*(6 + age//3)
            y = 15 + 3*age + side
            r = 2 + age//2
            alpha = 196 - 21*age
            a.oval((86, 79, 116, alpha), x-r, y-r, x+r, y+r)
            a.oval((182, 178, 202, alpha), x-r, y-r, x+r-1, y+r-2)
            a.oval((255, 234, 214, alpha), x-r+1, y-r, x, y-1)
            a.oval((211, 206, 220, alpha), x, y-r+1, x+r+1, y+1)
    return a.im


def paint(atlas):
    """Replace whole cells, including transparent pixels of the old art."""
    canvas = type(atlas)
    cars = [_body(canvas, i) for i in range(4)]
    player = cars[0]
    for i, body in enumerate([*cars, _truck(canvas)]):
        atlas.im.paste(_shadow(canvas, body), (i*32, 0))
    atlas.im.paste(_fuel(canvas, 0), (5*32, 0))

    for i, angle in enumerate((9, -9)):
        turn = player.rotate(angle, resample=Image.Resampling.NEAREST)
        atlas.im.paste(_shadow(canvas, turn), (i*32, 332))
    atlas.im.paste(_braking(canvas, _shadow(canvas, player)), (2*32, 332))
    for start, draw in ((3, _impact), (7, _fuel), (11, _smoke)):
        for frame in range(4):
            atlas.im.paste(draw(canvas, frame), ((start+frame)*32, 332))
