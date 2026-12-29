"""Original 64 x 128 roadside tiles. Coordinates are in screen space."""

from math import sin, tau
from random import Random


def _cycle(items):
    """Draw whole motifs across the join, in back-to-front order."""
    for offset in (-128, 0, 128):
        for x, y, *args in items:
            if -32 <= y + offset < 160:
                yield x, y + offset, *args


def _wave(y, frequency=1):
    return sin(tau * frequency * (y % 128) / 128)


def _beach(a):
    rng = Random(312)
    for y in range(128):
        shore = 29 + round(5*_wave(y) + 3*_wave(y+9, 3) + 2*_wave(y, 6))
        dune = shore + 16 + round(3*_wave(y+4, 4))
        foam = shore + round(1.5*_wave(y, 10))
        # Dry sand, wet sand, backwash, breaking surf and successive shallows.
        for x, color in (
            (dune+3, "90cc55"), (dune, "dbaf53"), (dune-2, "ffe795"),
            (shore+6, "f4bf71"), (foam+2, "ffedbb"), (foam, "f5fff4"),
            (foam-rng.choice((1, 2, 2, 3)), "94f8dc"), (shore-5, "3cdeca"),
            (shore-10+round(2*_wave(y, 5)), "15bdc2"),
            (shore-18+round(3*_wave(y+3, 3)), "098ec0"),
            (5+round(4*_wave(y+8, 2)), "136cb0"),
        ):
            a.line(color, 0, y, x, y)
        if y % 3 == 1:
            a.dot("fff8c2", shore+rng.randrange(7, 12), y)
            a.dot("d89f55", dune-rng.randrange(1, 5), y)
            a.dot("ffffed", foam-rng.randrange(3, 6), y)
        if y % 5 == 0:
            x = rng.randrange(1, shore-10)
            a.line("67efd8" if x > 10 else "36b9d9", x, y, x+2, y)
    for x, y in _cycle([(13, 2), (8, 31), (19, 51), (8, 80), (11, 115)]):
        a.line("6af4e2", x, y-7, x+3, y-4, x+3, y, x+1, y+2, x+1, y+6)
        a.line("dcfff3", x+2, y-4, x+2, y-1, x, y+1)
        a.dot("dcfff3", x-2, y+3)
    for x, y in ((6, 15), (17, 37), (7, 60), (13, 94)):
        a.line("c8fff7", x-1, y, x+1, y)
        a.line("ffffff", x, y-1, x, y+1)
    for x, y in ((36, 18), (37, 57), (34, 98)):
        a.line("db7545", x-2, y, x+2, y, x-1, y+2, x, y-2, x+1, y+2)
        a.dot("ffad58", x, y)


def _tree(a, x, y, light):
    shade, leaf, sun, glint = (
        ("11654d", "219751", "6fc648", "c3e956") if light else
        ("104f49", "137751", "30aa54", "7ad650")
    )
    a.oval("32894a", x-8, y-5, x+13, y+13)
    a.oval("184e43", x-9, y-8, x+10, y+10)
    for dx, dy, r in ((4, 4, 5), (-3, 5, 5), (6, -2, 5),
                      (-6, 0, 5), (1, -6, 5), (-2, -2, 5)):
        u, v = x+dx, y+dy
        a.oval(shade, u-r, v-r, u+r, v+r)
        a.oval(leaf, u-r, v-r, u+r-1, v+r-2)
        a.oval(sun, u-r+1, v-r, u+1, v)
        a.line(glint, u-3, v-3, u-2, v-4, u, v-4)
        a.line(leaf, u-2, v, u, v-2, u+1, v)
        a.dot(sun, u+3, v-1)


def _grove(a):
    rng = Random(405)
    for y in range(128):
        x = 26 + round(7*_wave(y+6, 2) + 3*_wave(y, 5))
        a.line("439c46", x, y, 63, y)
        a.line("2e854a", x+8, y, 63, y)
    for _ in range(58):
        x, y = rng.randrange(8, 58), rng.randrange(2, 128)
        a.line("388b44", x-1, y-1, x, y, x+2, y-2)
        a.dot("a2da54", x, y-1)
    for x, y, color in _cycle([(14, 3, "fff4bf"), (26, 31, "ff6993"),
                               (13, 54, "ff765e"), (33, 69, "fff8db"),
                               (16, 95, "fff5af"), (30, 113, "ff6484")]):
        for dx, dy in ((-4, 2), (0, -2), (4, 3), (3, -6)):
            u, v = x+dx, y+dy
            a.oval("287540", u-2, v, u+2, v+2)
            a.line(color, u-1, v, u+1, v)
            a.line(color, u, v-1, u, v+1)
            a.dot("ffac35", u, v)
    crowns = [(56, 1, True), (35, 9, False), (48, 20, True), (62, 34, False),
              (38, 43, True), (56, 56, False), (49, 71, True), (28, 81, False),
              (60, 89, False), (44, 96, True), (54, 112, False)]
    for args in _cycle(crowns):
        _tree(a, *args)


def _profile(points):
    """Angular, vertically periodic silhouette of a rock shelf."""
    return [round(x + (u-x)*i/(v-y))
            for (x, y), (u, v) in zip(points, points[1:])
            for i in range(v-y)]


def _shelf(a, edge, colors):
    # Each layer projects a little farther down and right than the one above.
    for dx, dy, color in zip((6, 4, 3, 2, 0, 0), (11, 8, 5, 3, 1, 0), colors):
        for y in range(128):
            a.line(color, 0, y, edge[y-dy]+dx, y)
    for y, x in enumerate(edge):
        if x <= edge[y-1]:
            a.line(colors[-2], x-1, y, x, y)


def _mesa(a):
    low = _profile([(40, 0), (48, 8), (48, 18), (37, 25), (37, 40), (46, 48),
                    (46, 58), (32, 66), (32, 77), (49, 89), (49, 105),
                    (42, 109), (36, 109), (32, 120), (40, 128)])
    high = _profile([(16, 0), (25, 8), (25, 18), (14, 24), (14, 32), (22, 38),
                     (22, 48), (31, 53), (17, 61), (9, 63), (9, 75), (24, 84),
                     (24, 91), (32, 95), (32, 100), (13, 110), (9, 121), (16, 128)])
    _shelf(a, low, ("b3563f", "652f3c", "8c393b", "bd5036", "ffa454", "e36a37"))
    _shelf(a, high, ("9a3f37", "58283a", "883039", "c95236", "ffd477", "f79a4b"))
    for edge in (low, high):
        for y in (5, 15, 30, 42, 53, 71, 86, 94, 101, 117):
            x = edge[y]
            a.line("b95338", x-7, y-2, x-4, y-2, x-2, y, x, y)
            a.line("ffbd64", x-6, y-1, x-4, y-1)
    for x, y in ((7, 10), (24, 29), (8, 44), (36, 51), (22, 71),
                 (9, 88), (40, 101), (21, 118), (51, 123)):
        a.poly("9d4539", x-4, y, x, y-4, x+4, y, x+4, y+2, x, y+3, x-4, y+1)
        a.poly("ffd17c", x-4, y, x-1, y-4, x+2, y-4, x+3, y-2, x, y, x-4, y)
        a.poly("ea793e", x+3, y-2, x+3, y, x, y+2, x, y)


def _gorge(a):
    bank = _profile([(20, 0), (12, 8), (12, 17), (24, 24), (24, 40), (15, 45),
                     (15, 60), (25, 69), (25, 79), (18, 84), (12, 92),
                     (12, 103), (23, 112), (23, 125), (20, 128)])
    for y, x in enumerate(bank):
        river = 48 + round(5*_wave(y+5, 2) + 3*_wave(y, 4))
        for u, color in ((x-2, "ffb566"), (x, "87303a"), (x+3, "52283c"),
                         (bank[y-6]+7, "733041"), (bank[y-11]+9, "391f38"),
                         (river-9, "144166"), (river-6, "177b99"),
                         (river+3, "27b2b5"), (river+7, "187897"),
                         (river+9, "30223e"), (river+13, "703141"),
                         (river+16, "bc523d")):
            a.line(color, u, y, 63, y)
        if y % 19 in (3, 4, 5, 6, 7, 9):
            a.dot("9ce7cb", river-3, y)
            a.dot("61daca", river+2, y-2)
    for x, y in ((48, 19), (44, 45), (55, 66), (42, 113)):
        a.line("97efd6", x-2, y+1, x, y+6, x+2, y+1)
        a.oval("352540", x-2, y-2, x+2, y+2)
        a.line("a45950", x-1, y-1, x+1, y-1)
    for x, y in ((13, 35), (15, 74), (12, 120)):
        a.oval("af583d", x-2, y, x+5, y+2)
        a.line("345440", x-3, y-7, x-3, y-4, x+3, y-4, x+3, y-8, width=2)
        a.rect("286342", x-1, y-10, x+1, y)
        a.line("95bd56", x-1, y-9, x-1, y-1)
        a.dot("ff6554", x, y-11)


def _rail(a):
    rng = Random(185)
    a.rect("514e66", 0, 0, 41, 127)
    a.rect("373852", 3, 0, 36, 127)
    for _ in range(255):
        x, y = rng.randrange(42), rng.randrange(128)
        a.line(rng.choice(("292941", "55546a", "74768a")), x, y, x+1, y)
    for y in range(1, 128, 8):
        a.rect("242137", 5, y, 34, y+4)
        a.rect("805651", 5, y, 33, y+2)
        a.line("bc8263", 5, y, 33, y)
        for x in (11, 27):
            a.rect("282339", x-3, y, x+4, y+3)
            a.line("8a8092", x-2, y+1, x+3, y+1)
    for x in (11, 27):
        for dx, c in enumerate(("1f1c33", "d8e3e3", "858da8", "424463", "201e34")):
            a.line(c, x+dx-1, 0, x+dx-1, 127)
        for y in (3, 67):
            a.rect("4a4861", x, y, x+1, y+1)
    a.rect("36354c", 40, 0, 42, 127)
    for y in range(0, 128, 16):
        a.rect("87849b", 40, y, 41, y+13)
    for y in (16, 88):
        a.rect("46445e", 45, y+2, 57, y+24)
        a.rect("232037", 43, y, 54, y+21)
        a.rect("9d9aab", 44, y+1, 53, y+20)
        a.rect("464861", 45, y+2, 52, y+19)
        for dy, color, glow in ((6, "ff323e", "ffe89d"), (14, "13504e", "28846c")):
            a.oval("221f30", 45, y+dy-3, 52, y+dy+3)
            a.oval(color, 46, y+dy-2, 51, y+dy+2)
            a.line(glow, 47, y+dy-1, 49, y+dy-1)
    a.rect("2a293f", 41, 52, 55, 69)
    for y in range(53, 68, 5):
        a.poly("ffc04a", 42, y+2, 46, y, 54, y, 50, y+2)


def _fan(a, x, y):
    for r, c in ((10, "29273f"), (9, "b7bccd"), (8, "535773"), (7, "1d2036")):
        a.oval(c, x-r, y-r, x+r, y+r)
    for dx, dy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
        u, v = x+5*dx, y+5*dy
        a.poly("7988a0", x, y, u+2*dy, v-2*dx, u+dx, v+dy,
               u-3*dy, v+3*dx, x-2*dy, y+2*dx)
        a.line("b4c4cf", u+2*dy, v-2*dx, u+dx, v+dy)
    a.oval("34324b", x-2, y-2, x+2, y+2)
    a.rect("f7ac44", x-1, y-1, x, y)


def _factory(a):
    a.rect("41415c", 17, 0, 63, 127)
    for x, y, bottom in ((10, 5, 65), (17, 78, 118)):
        a.rect("292a45", x+3, y+3, 63, bottom+5)
        a.rect("23223b", x, y, 63, bottom)
        a.rect("bac1d1", x+1, y+1, 63, bottom-3)
        a.rect("575d79", x+3, y+3, 63, bottom-5)
        for u in range(x+4, 64, 6):
            a.rect("717b96", u, y+4, u+4, bottom-6)
            a.line("8892a5", u, y+4, u, bottom-6)
        for u in range(x+4, 64, 9):
            a.rect("ec923c", u, bottom-2, u+4, bottom-1)
    for x in (25, 48):
        _fan(a, x, 22)
    for y in (85, 99):
        a.rect("30314e", 23, y, 52, y+11)
        for x in range(24, 52, 7):
            a.rect("426692", x, y+1, x+5, y+8)
            a.poly("57afc9", x, y+1, x+5, y+1, x, y+7)
            a.line("a4e2e1", x, y+1, x+5, y+1)
    # Paired feed pipes with cast shadows, elbows and coupling bands.
    for x, y in ((22, 42), (12, 52)):
        a.line("353750", x+2, 81, x+2, y+3, 63, y+3, width=7)
        for d, color in enumerate(("28253b", "c16438", "ffdf84", "ffa640", "ce6331", "562e3f")):
            a.line(color, x+d-2, 78, x+d-2, y+d-2, 63, y+d-2)
        for u in (32, 54):
            a.rect("38364b", u, y-3, u+3, y+4)
            a.rect("b8b5bb", u+1, y-2, u+2, y+1)
        a.rect("35334c", x-3, 69, x+4, 72)
        a.rect("aaa7b7", x-2, 70, x+1, 71)
    for x, c in enumerate(("25233d", "ceced5", "9293a8", "555870", "31324c"), 59):
        a.line(c, x, 0, x, 127)
    for y in range(0, 128, 16):
        a.rect("3a3b55", 58, y, 63, y+2)
        a.line("acb5c7", 59, y+1, 61, y+1)


def _pine(a, x, y):
    a.oval("162c46", x-5, y-2, x+8, y+4)
    a.rect("141c37", x-1, y-4, x+1, y+1)
    for h, w in ((2, 7), (7, 6), (12, 4)):
        v = y-h
        a.poly("101d39", x, v-10, x-w, v, x-3, v-1, x, v+1,
               x+3, v-1, x+w, v)
        a.poly("1c5369", x, v-9, x-w+1, v-2, x-2, v-3, x, v-1, x+2, v-3)
        a.poly("548cbc", x, v-10, x-w+1, v-3, x-2, v-4, x, v-2,
               x+1, v-4, x+w-1, v-3)
        a.line("b9efff", x, v-10, x-1, v-7, x-w+2, v-4)
        a.line("82c9e9", x, v-6, x+1, v-5)


def _ridge(a):
    edge = _profile([(17, 0), (24, 7), (24, 17), (13, 23), (5, 25),
                     (5, 34), (20, 43), (20, 60), (12, 68), (12, 82),
                     (24, 91), (24, 103), (6, 113), (6, 117), (17, 128)])
    _shelf(a, edge, ("17253e", "131831", "242d54", "394773", "9ad1e8", "4e76a0"))
    for args in _cycle([(44, 1), (11, 9), (29, 19), (44, 29), (36, 40),
                        (8, 52), (50, 60), (32, 67), (43, 83), (6, 87),
                        (46, 99), (33, 108), (14, 110), (26, 125)]):
        _pine(a, *args)


def _chalet(a, x, y):
    a.rect("142039", x-9, y-13, x+14, y+4)
    a.rect("331e3b", x-10, y-12, x+10, y)
    a.rect("6f3f51", x-9, y-6, x+9, y-1)
    for u in (x-7, x+4):
        a.rect("de6c35", u-1, y-6, u+4, y-1)
        a.rect("ffca51", u, y-5, u+3, y-2)
        a.line("fff7b3", u, y-5, u+3, y-5)
        a.line("a84d35", u+2, y-5, u+2, y-2)
    a.rect("291f39", x-1, y-4, x+1, y)
    a.rect("171b38", x-12, y-18, x+12, y-7)
    a.rect("49669d", x-11, y-17, x+11, y-8)
    a.rect("91cbea", x-11, y-17, x+11, y-14)
    a.line("dcf6ff", x-11, y-13, x+11, y-13)
    for u in range(x-11, x+11, 4):
        a.line("6285b9", u, y-12, u, y-9)
    a.rect("472f4b", x+4, y-19, x+7, y-15)
    a.line("badcf3", x+4, y-19, x+7, y-19)
    a.line("a3dbf1", x-11, y-8, x+11, y-8)


def _village(a):
    for y in range(128):
        x = 23 + round(7*_wave(y, 2))
        a.line("1e3853", x+5, y, 63, y)
        a.line("3b5f80", x-4, y, x+4, y)
        a.dot("6083a2", x-4, y)
    for x, y in ((19, 13), (25, 43), (15, 67), (34, 83), (25, 112)):
        a.oval("4b485e", x-5, y-3, x+5, y+4)
        a.oval("856054", x-3, y-2, x+3, y+2)
        a.line("181f38", x, y-6, x, y)
        a.oval("e47939", x-2, y-7, x+2, y-3)
        a.rect("fff292", x-1, y-6, x+1, y-4)
    for x, y, draw in _cycle([(53, 8, _chalet), (39, 17, _pine), (57, 30, _pine),
                              (39, 50, _chalet), (59, 58, _pine), (32, 71, _pine),
                              (52, 90, _chalet), (58, 112, _pine), (35, 122, _pine)]):
        draw(a, x, y)


def _freight(a, engine):
    # The consist runs down the left siding. Buffers meet at the cell edges.
    a.rect("18192e", 11, 0, 20, 47)
    a.rect("101528", 3, 2, 28, 45)
    for x in (5, 24):
        for y in (5, 34):
            a.rect("081426", x, y, x+3, y+8)
    a.rect("762843", 4, 3, 27, 44)
    a.rect("d84338", 5, 3, 25, 42)
    a.line("ffac56", 5, 42, 5, 3, 25, 3)
    if engine:
        a.rect("23243d", 8, 5, 23, 26)
        for y in (6, 17):
            a.oval("707493", 11, y, 20, y+8)
            a.oval("33334a", 13, y+1, 19, y+7)
            a.line("9498ad", 15, y+1, 15, y+7)
            a.line("9498ad", 13, y+4, 18, y+4)
        a.rect("ffab33", 5, 28, 26, 42)
        a.rect("ffeb7e", 6, 28, 24, 30)
        a.rect("142038", 6, 33, 25, 38)
        for x in (7, 17):
            a.rect("3f758d", x, 34, x+7, 36)
            a.line("94dbde", x, 36, x+4, 36)
            a.rect("fffeae", x+2, 40, x+5, 42)
    else:
        for y in range(6, 40, 4):
            a.line("f77f39", 7, y, 23, y)
            a.line("a02f3a", 7, y+1, 23, y+1)
        a.rect("ffedba", 7, 30, 12, 37)
        a.line("cf3732", 9, 31, 9, 34)
        a.dot("cf3732", 9, 36)


def _sail(a):
    a.poly("174b71", 9, 32, 15, 9, 22, 32, 19, 37, 12, 37)
    a.poly("fff7d5", 10, 31, 15, 11, 20, 31, 18, 35, 12, 35)
    a.line("985441", 15, 8, 15, 32)
    a.poly("ff483c", 14, 10, 14, 29, 8, 27)
    a.poly("ffffff", 16, 13, 16, 30, 22, 27)
    a.line("ffdc39", 9, 25, 14, 20)
    for x, sign in ((11,-1),(19,1)):
        a.line("92f7f2", x, 36, x+3*sign, 40, x+4*sign, 44)
        a.dot("f0fffc", x+2*sign, 42)


def paint(atlas):
    for i in range(2):
        car = type(atlas)(32, 48)
        _freight(car, i == 0)
        atlas.place(car.im, 192 + i*32, 0)
    boat = type(atlas)(32, 48)
    _sail(boat)
    atlas.place(boat.im, 480, 332)
    themes = (("59b854", _beach, _grove), ("d98248", _mesa, _gorge),
              ("67647b", _rail, _factory), ("264960", _ridge, _village))
    for theme, (base, left, right) in enumerate(themes):
        for y, draw, inner in ((0, left, 60), (384, right, 0)):
            tile = type(atlas)(64, 128)
            tile.rect(base, 0, 0, 63, 127)
            draw(tile)
            tile.rect(base, inner, 0, inner+3, 127)
            atlas.place(tile.im, 256 + 64*theme, y)
