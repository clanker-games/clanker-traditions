"""The clog race: a village street in Indonesia on the seventeenth of August,
hung with red and white. The lanes are those of `lane` in src/clog_race.rs.
"""
from kit import *
from nature import flower, palm

RED, PALE = "#cf3a36", "#e6dcc6"
BAMBOO, BAMBOO_TOO = "#c3aa4e", "#a98f3e"
ROAD = alike("#a5835c", "#9d7c56", "#ae8b63")
LANE = alike("#b9966c", "#b28f66", "#c19d73")
GREENS = alike("#549145", "#4d8840", "#5f9b4c")
ROOFS = alike("#b04f36", "#a64831", "#ba573c")
LANES = (26.0, -40.0)


def street():
    """A piece of the street, 160 long, that fits its like."""
    def color(x, y):
        if -89 < y < 76:
            lane = any(abs(y - at) < 25 for at in LANES)
            return (LANE if lane else ROAD)[int(abs(math.sin(x * TAU / 80 + y * 0.09)) * 2.99) % 3]
        return GREENS[int(abs(math.sin(x * TAU / 160 + y * 0.05) + math.sin(y * 0.03)) * 1.6) % 3]
    out = Solid()
    for y0, y1, step in ((-430, -250, 60), (-250, -92, 40), (-92, 80, 24), (80, 180, 40)):
        out.add(ground(0, 160, y0, y1, step, lambda x, y: -0.2, color, int(y1 + 500), 0.3, 2))
    # A gutter and a kerb of stones, whitewashed one in two, as for the feast.
    for y in (-92, 80):
        for at in range(10):
            out.add(box(14.6, 5.5, 4.2, PALE if at % 2 else RED, 0.9).move(8 + at * 16, y, 0.8))
    for lane in LANES:
        for side in (-1, 1):
            for at in range(4):
                out.add(slab([(-15, -0.9), (15, -0.9), (15, 0.9), (-15, 0.9)], 0.3, "#ece2cc").move(20 + at * 40, lane + side * 24, -0.1))
    return out


def clog(color):
    """One plank for four, 68 long, with a strap for each foot."""
    outline = [(-34, -2.6), (-32, -3.3), (30, -3.3), (33.4, -2.4), (34.6, 0), (33.4, 2.4), (30, 3.3), (-32, 3.3), (-34, 2.6)]
    out = slab(outline, 2.9, "#dba968", "#b67d45").move(0, 0, 0.1)
    out.add(slab([(x * 0.985, y * 0.55) for x, y in outline], 0.35, color).move(0, 0, 2.95))
    for at in range(4):
        x = (1.5 - at) * 15
        out.add(tube([(x, -3.2, 2.8), (x, -2.6, 5.2), (x, 0, 6.2), (x, 2.6, 5.2), (x, 3.2, 2.8)], 1.5, 4, "#4a4260", closed=False))
    return out


def hurdle():
    """A bar to hop, 40 across and at the height of the rules' bars."""
    bar = Solid()
    for at in range(7):
        bar.add(lathe([(1.9, -2.86), (1.9, 2.86)], 7, RED if at % 2 == 0 else PALE).turn("x", math.pi / 2).move(0, (at - 3) * 5.7, 7))
    for side in (-1, 1):
        bar.add(lathe([(2.0, 0), (1.7, 0.6), (1.7, 9.5), (0, 10)], 6, BAMBOO).move(0, side * 20.5, 0), box(9, 3, 1.6, BAMBOO_TOO).move(0, side * 20.5, 0.8))
    down = Solid()
    for at in range(7):
        down.add(lathe([(1.9, -2.86), (1.9, 2.86)], 7, RED if at % 2 == 0 else PALE).turn("x", math.pi / 2).move(0, (at - 3) * 5.7, 1.9))
    return bar, down


def house(wall, door, seed):
    """A house on a low plinth, with a porch and a roof of tiles in two tiers."""
    out = box(74, 50, 6, "#a79a90", 1).move(0, 0, 2).add(box(66, 40, 34, wall).move(0, -3, 21))
    out.add(hip(94, 70, 13, ROOFS[0], 0, 0.62).move(0, 0, 36).dappled(seed, 3), hip(62, 42, 21, ROOFS[2], 0, 0.45).move(0, -3, 47).dappled(seed + 1, 3))
    out.add(box(30, 2.6, 2.6, ROOFS[1]).move(0, -3, 68))
    for x in (-34, -12, 12, 34):
        out.add(tube([(x, 21, 4), (x, 21, 37)], 1.5, 6, PALE))
    out.add(box(14, 2.4, 25, door, 0.6).move(0, 17.6, 17), box(1, 3, 25, mix(door, "#2c2a5c", 0.4)).move(0, 17.8, 17))
    for x in (-22, 22):
        out.add(box(15, 2, 14, PALE, 0.6).move(x, 17.4, 22), box(5.6, 2.8, 11, door).move(x - 3.4, 17.4, 22), box(5.6, 2.8, 11, door).move(x + 3.4, 17.4, 22))
    for x in (-29, 29):
        out.add(lathe([(2.6, 0), (3.6, 4), (3.2, 5)], 7, "#b5653f").move(x, 26, 0), ball(4.2, "#5ba04a", 6, 4).rough(seed, 0.7).move(x, 26, 8))
    return out


def stall():
    """A cart that sells snacks, under a striped awning."""
    out = box(34, 16, 14, "#3f9a94", 1).move(0, 0, 11).add(box(36, 18, 2, "#d9b070").move(0, 0, 19))
    for x in (-11, 11):
        wheel = lathe([(5.5, -1), (5.5, 1)], 10, "#4a4260").turn("x", math.pi / 2)
        out.add(wheel.move(x, 9.4, 5))
    for x in (-15, 15):
        for y in (-7, 7):
            out.add(tube([(x, y, 19), (x, y, 41)], 0.9, 4, PALE))
    for at in range(6):
        a, b = -21 + at * 7, -14 + at * 7
        p = [out.corner(*place) for place in ((a, -13, 40), (b, -13, 40), (b, 0, 47), (a, 0, 47), (b, 14, 38), (a, 14, 38))]
        color = RED if at % 2 else PALE
        out.quad(p[0], p[1], p[2], p[3], color)
        out.quad(p[3], p[2], p[4], p[5], color)
    for x, color in ((-10, "#f0b92e"), (-3, "#ee8230"), (4, "#cf4a6a"), (11, "#6fb04a")):
        out.add(lathe([(2.4, 0), (2.6, 5), (1.6, 6), (0, 6.4)], 7, [color, color, PALE]).move(x, 2, 20))
    return out


def gate():
    """The arch over the line: two pillars and a beam in red and white."""
    out = Solid()
    for y in (-78, 62):
        out.add(box(13, 13, 60, PALE, 1).move(0, y, 30), box(15, 15, 9, RED, 1).move(0, y, 4))
        for z, wide, color in ((62, 17, RED), (67, 13, PALE), (71.5, 9, RED), (75, 5, "#f0b92e")):
            out.add(box(wide, wide, 4.6, color, 0.8).move(0, y, z))
        out.add(box(13.6, 13.6, 12, RED, 0.8).move(0, y, 34))
    out.add(box(6, 128, 14, RED, 0.8).move(0, -8, 52), box(6.6, 128, 4, PALE).move(0, -8, 43.5))
    for at in range(9):
        out.add(ball(2.1, "#f0b92e", 6, 3).move(3.6, -56 + at * 12, 52))
    return out


def flags():
    """A string of little red and white flags, 90 long."""
    out, many = Solid(), 9
    drop = lambda share: -4.0 * share * (1 - share) * 15
    path = [(90 * at / 6, 0, drop(at / 6)) for at in range(7)]
    out.add(tube(path, 0.4, 3, PALE, closed=False))
    for at in range(many):
        share = (at + 0.5) / many
        x, z = 90 * share, drop(share)
        a, b = out.corner(x - 3.3, 0, z), out.corner(x + 3.3, 0, z)
        c, e = out.corner(x + 3.3, 0.6, z - 4.6), out.corner(x - 3.3, 0.6, z - 4.6)
        f, g = out.corner(x + 3.3, 1.0, z - 9.2), out.corner(x - 3.3, 1.0, z - 9.2)
        out.quad(a, b, c, e, RED)
        out.quad(e, c, f, g, "#efe7d4")
    return out


def banner(colors):
    """A tall banner on a bamboo pole that bends over at the top."""
    path = [(0, 0, 0), (0, 0, 40), (1, 0, 66), (6, 0, 84), (14, 0, 92)]
    out = tube(path, [1.7, 1.4, 1.1, 0.9, 0.6], 5, BAMBOO)
    left, right = [], []
    for at in range(7):
        z = 86 - at * 10.5
        x = {0: 7.0, 1: 3.2, 2: 1.4}.get(at, 0.8)
        left.append(out.corner(x, 0, z))
        right.append(out.corner(x + 13 - at * 0.9 + (at % 2) * 1.5, 1.2 * (-1) ** at, z - 2))
    for at in range(6):
        out.quad(left[at], left[at + 1], right[at + 1], right[at], colors[at % len(colors)])
    return out


def hen():
    out = ball(3.4, "#c9743c", 7, 4, 0.9).size(1.25, 0.9, 1).move(0, 0, 4.6).add(ball(1.8, "#d98a4a", 6, 4).move(3.6, 0, 8), box(1.6, 0.9, 0.8, "#f0b92e").move(5.6, 0, 7.8), box(1.4, 0.7, 1.7, RED).move(3.6, 0, 10))
    out.add(leaf(5, 4, "#3a4a5c", -0.8, 2, 1.0).turn("z", math.pi).move(-3, 0, 5.5))
    for y in (-1, 1):
        out.add(tube([(0.3, y, 2.4), (0.3, y, 0)], 0.4, 3, "#f0b92e"))
    return out


def solids():
    bar, down = hurdle()
    return {
        "street": street().pieces(90),
        "clog_0": clog("#cf3a36"),
        "clog_1": clog("#3a76dc"),
        "hurdle": bar,
        "hurdle_down": down,
        "house_a": house("#ecd49c", "#2f8a80", 3).pieces(200),
        "house_b": house("#a8cfc4", "#b5653f", 5).pieces(200),
        "stall": stall(),
        "gate": gate().pieces(400),
        "merah": flags(),
        "post": tube([(0, 0, -2), (0, 0, 22), (0, 0, 44), (0, 0, 66)], [2.0, 1.9, 1.7, 1.5], 6, [BAMBOO, BAMBOO_TOO, BAMBOO]),
        "banner_0": banner([RED, "#f0b92e"]),
        "banner_1": banner(["#2f8a80", "#f0b92e", "#ee8230"]),
        "banner_2": banner(["#8850d0", "#ec70a8"]),
        "palm": palm(3),
        "hen": hen(),
        "hibiscus": flower("#dc4a5a", tall=6),
    }
