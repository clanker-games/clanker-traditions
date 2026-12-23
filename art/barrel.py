"""The barrel: the square of a Danish town in the snow, at Fastelavn.

The barrel is LID of src/barrel.rs round, 104, and its planks PLANK, 26 by 13.
What hangs has its lid at z = 0 here. There is no cat in it: see
docs/rounds/barrel.md.
"""
from kit import *

SNOW = alike("#c3cddd", "#bcc6d8", "#cad3e1")
COBBLE = alike("#8f93a6", "#868a9e", "#989cae")
OAK = alike("#b98a52", "#b0824b", "#c2935a")
STAVES = alike("#9a6338", "#8c5831", "#a66d40")
IRON, RED, WHITE = "#6b7290", "#cf3a36", "#e2dccf"
SWEETS = ["#e8483d", "#f3bf2e", "#4fb868", "#ec70a8", "#4a92ea"]
SIDES = 22


def square():
    def color(x, y):
        far = math.hypot(x / 214, (y + 14) / 172) + 0.05 * math.sin(x * 0.06) + 0.05 * math.sin(y * 0.09)
        if far < 1:
            return COBBLE[int(abs(math.sin(x * 0.05 + y * 0.07)) * 2.99) % 3]
        if y < -190 and abs(x + 20 * math.sin(y * 0.03)) < 30:
            return COBBLE[0]
        return SNOW[int(abs(math.sin(x * 0.021 + y * 0.031) + math.sin(x * 0.043)) * 1.7) % 3]
    return ground(-560, 560, -470, 250, 30, lambda x, y: 0.0 if math.hypot(x / 230, (y + 14) / 190) < 1 else 2.2 + 1.6 * math.sin(x * 0.07) * math.sin(y * 0.06), color, 33, 0.3, 2)


def town(at):
    """One house of the row, 88 wide and 70 deep. Each has its own gable."""
    wall = ["#d69a34", "#b8503e", "#4f80bc", "#dcc79c", "#6f8f62"][at]
    tall = (118, 134, 122, 140, 126)[at]
    trim = WHITE if at != 3 else "#8a4a3a"
    out = box(86, 70, tall, wall).move(0, 0, tall / 2).add(box(88, 72, 9, "#6d7088", 0.8).move(0, 0, 4))
    if at in (0, 4):
        # Timber frames.
        beam = "#5c3f3a"
        for x in (-41, -14, 14, 41):
            out.add(box(3.6, 2, tall, beam).move(x, 35.4, tall / 2))
        for z in (44, 82, tall - 2):
            out.add(box(86, 2.2, 3.6, beam).move(0, 35.6, z))
        for x in (-27.5, 27.5):
            out.add(box(3, 1.8, 34, beam).turn("y", 0.62 if x > 0 else -0.62).move(x, 35.2, 63))
    if at in (1, 3):
        # A gable in steps, with snow on each.
        for step in range(4):
            wide, z = 86 - step * 21, tall + step * 13
            out.add(box(wide, 7, 13.4, wall).move(0, 31.6, z + 6), box(wide + 3, 9, 2.6, "#dfe5ee", 0.8).move(0, 31.6, z + 13.6))
        out.add(gable(70, 82, 46, "#a8b2c6", wall, 0).turn("z", math.pi / 2).move(0, -6, tall))
        out.add(lathe([(5, 0), (5, 2)], 10, trim).turn("x", -math.pi / 2).move(0, 35.4, tall + 22), lathe([(3.4, 0), (3.4, 2.6)], 10, "#ffc865").turn("x", -math.pi / 2).move(0, 35.4, tall + 22))
    else:
        out.add(gable(88, 70, 40, "#cdd6e4", wall, 5).move(0, 0, tall))
        for x in (-22, 22):
            out.add(box(17, 22, 18, wall).move(x, 24, tall + 10), gable(17, 24, 10, "#dfe5ee", wall, 2).turn("z", math.pi / 2).size(1, 1, 1).move(x, 24, tall + 19))
            out.add(box(9, 2, 11, trim, 0.5).move(x, 35.4, tall + 11), box(6, 2.8, 8, "#ffc865").move(x, 35.4, tall + 11))
        out.add(box(11, 11, 26, "#9a4a3c").move(26, -8, tall + 34), box(13, 13, 3, "#dfe5ee", 0.8).move(26, -8, tall + 48))
    lit = Dice(at + 40)
    for row in range(2):
        for spot in range(3):
            x, z = -27.5 + spot * 27.5, 63 + row * 38
            if z > tall - 12:
                continue
            glow = lit.unit() < 0.55
            out.add(box(15, 2.4, 22, trim, 0.7).move(x, 35.6, z), box(10.6, 3.2, 17.6, "#ffc865" if glow else "#4c5f86").move(x, 35.6, z))
            out.add(box(1.4, 4.0, 17.6, trim).move(x, 35.6, z), box(10.6, 4.0, 1.4, trim).move(x, 35.6, z + 2), box(17, 6, 2.2, "#dfe5ee", 0.6).move(x, 36.4, z - 11.6))
    # A door, and a shop's window under an awning.
    out.add(box(17, 2.4, 30, trim, 0.7).move(-27, 35.6, 18), box(12.6, 3.2, 26, ("#3a6f5c", "#3a4a78", "#a83f36", "#3a6f5c", "#a83f36")[at]).move(-27, 35.6, 17))
    out.add(box(42, 2.4, 22, trim, 0.7).move(13, 35.6, 20), box(37, 3.2, 17, "#ffd27a").move(13, 35.6, 20))
    for stripe in range(6):
        a, b = -9 + stripe * 7.4, -1.6 + stripe * 7.4
        p = [out.corner(*place) for place in ((a, 36, 37), (b, 36, 37), (b, 48, 30), (a, 48, 30))]
        out.quad(*p, WHITE if stripe % 2 else ("#cf3a36", "#3a76dc", "#cf3a36", "#5b9647", "#e0a02e")[at])
    return out


def staves():
    """The side of the barrel, open at the top, and its hoops."""
    rings = [(100, -92), (107.5, -91), (111, -68), (112.6, -46), (111, -24), (107.5, -1.5), (103, 0.4), (101, -4)]
    side = lathe(rings, SIDES, lambda band, at: STAVES[(at * 2 + band // 4) % 3] if band < 5 else "#c08a52", math.pi / SIDES, closed=False).dappled(4, 2)
    hoops = Solid()
    for low, high, r0, r1 in ((-88, -80, 109.6, 111), (-62, -55, 112.8, 113.6), (-36, -29, 113.6, 112.6), (-12, -4, 111, 109)):
        hoops.add(lathe([(r0 - 1.6, low), (r0 + 0.8, low + 0.6), (r1 + 0.8, high - 0.6), (r1 - 1.6, high)], SIDES, IRON, math.pi / SIDES, closed=False))
    return side, hoops


def sweets():
    """The dark inside, and what lies in it."""
    out = lathe([(104, -72), (0, -70)], SIDES, "#4a2f2c", closed=False)
    dice = Dice(8)
    for at in range(64):
        angle, far = at * 2.4, 90 * math.sqrt((at + 0.5) / 64)
        color = SWEETS[at % 5]
        one = ball(dice.between(4.6, 6.4), color, 5, 3, 0.8)
        out.add(one.move(far * math.cos(angle), far * math.sin(angle), -67))
    return out


def sweet(color, at):
    """A wrapped sweet, or a round one with a swirl."""
    if at % 2:
        out = lathe([(3.6, -1.2), (4.2, 0), (3.6, 1.2)], 9, lambda band, side: color if side % 2 else WHITE)
        return out
    out = ball(2.8, color, 6, 4, 0.9)
    for side in (-1, 1):
        out.add(lathe([(0.5, 0), (2.4, 3.2)], 6, WHITE, closed=False).turn("y", side * math.pi / 2).move(side * 2.4, 0, 0))
    return out


def plank(at):
    """Of the lid: its top is at z = 0 and it is 5 thick."""
    dice = Dice(at + 3)
    out = box(25.2, 12.2, 5, OAK[at % 3], 0.5).move(0, 0, -2.5)
    for _ in range(2):
        x, y, long = dice.between(-5, 5), dice.between(-4, 4), dice.between(8, 14)
        a, b, c, e = (out.corner(*place) for place in ((x - long / 2, y - 0.2, 0.12), (x + long / 2, y - 0.4, 0.12), (x + long / 2, y + 0.3, 0.12), (x - long / 2, y + 0.4, 0.12)))
        out.quad(a, b, c, e, "#94683c")
    for x in (-11, 11):
        out.add(slab([(-0.7, 0), (0, -0.7), (0.7, 0), (0, 0.7)], 0.3, IRON).move(x, 0, 0))
    return out


def worn(at):
    """Cracked from end to end, and the second time wide open and splintered."""
    out = box(25.2, 12.2, 5, ("#b98a50", "#a06c38")[at], 0.5).move(0, 0, -2.5)
    line = [(-12.4, 0.6), (-8, -1.2), (-4.4, 0.9), (-0.6, -0.8), (3.2, 1.5), (7.4, -0.6), (12.4, 0.8)]
    wide = (0.5, 1.15)[at]

    def crack(points, widths):
        for (x0, y0), (x1, y1), w0, w1 in zip(points, points[1:], widths, widths[1:]):
            a, b, c, e = (out.corner(*place) for place in ((x0, y0 - w0, 0.16), (x1, y1 - w1, 0.16), (x1, y1 + w1, 0.16), (x0, y0 + w0, 0.16)))
            out.quad(a, b, c, e, "#4a2a22")

    crack(line, [wide * share for share in (0.5, 0.8, 1, 1.2, 1, 0.8, 0.5)])
    for from_, tip in (((-4.4, 0.9), (-1.4, 4.4)), ((3.2, 1.5), (6.0, 5.0)), ((-0.6, -0.8), (2.8, -4.8)), ((-8, -1.2), (-10.6, -4.6)))[: (1, 4)[at]]:
        crack([from_, tip], [wide * 0.7, 0.05])
    return out


def half():
    """Half of a plank that has split, its broken end at x = 0."""
    out = Solid()
    broken = [(0.4, -6.1), (-1.6, -4), (1.0, -2), (-1.2, 0.4), (1.4, 2.6), (-0.8, 4.4), (0.6, 6.1)]
    outline = broken + [(11.6, 6.1), (11.6, -6.1)]
    return out.add(slab(outline, 4.4, "#7d5330", "#5a3a2c").move(0, 0, -4.4))


def club():
    """Along +x from the hand, as long as the round draws it."""
    return lathe([(0, -1.6), (1.4, -1), (1.1, 1), (1.2, 7), (2.4, 11), (2.7, 16), (2.0, 18.4), (0, 18.8)], 8, ["#5a4a66", RED, "#c08a52", "#a8743f", "#b98048", "#b98048", "#a8743f"]).turn("y", math.pi / 2)


def twigs():
    """Birch twigs tied with ribbons and paper, in a pot, as for the day."""
    out, dice = lathe([(5, 0), (7, 6), (6, 12), (7, 13)], 8, ["#3a6f9c", "#4a80ac", WHITE]), Dice(5)
    for at in range(7):
        angle, lean = at * 2.4, dice.between(0.15, 0.5)
        tip = (lean * 38 * math.cos(angle), lean * 38 * math.sin(angle), 12 + 34 * math.cos(lean))
        out.add(tube([(0, 0, 10), (tip[0] * 0.4, tip[1] * 0.4, 28), tip], [0.8, 0.6, 0.3], 3, "#7a5a50", closed=False))
        out.add(ball(2.2, SWEETS[at % 5], 5, 3).move(*tip), leaf(6, 3.4, SWEETS[(at + 2) % 5], 0.8, 2).turn("z", angle).move(tip[0] * 0.7, tip[1] * 0.7, 26 + tip[2] * 0.3))
    return out


def lamp_post():
    out = lathe([(5, 0), (4, 4), (2, 7), (1.6, 50), (3, 52)], 8, IRON)
    glass = lathe([(3.4, 52), (5.2, 62)], 6, "#ffd98a")
    glass.faces = [(a, b, c, color, lift, True) for a, b, c, color, lift, _ in glass.faces]
    return out.add(glass, lathe([(6.4, 62), (3, 67), (0, 70)], 6, ["#dfe5ee", "#dfe5ee"]))


def bale():
    return box(26, 14, 13, "#d9b04e", 1.4).move(0, 0, 6.5).add(box(1.4, 14.6, 13.6, "#a8743f").move(-6, 0, 6.5), box(1.4, 14.6, 13.6, "#a8743f").move(6, 0, 6.5), box(24, 12, 1.6, "#dfe5ee", 0.7).move(0, 0, 13.6)).dappled(3, 3)


def flags():
    """Danish flags on a string, 110 long."""
    out, many = Solid(), 8
    drop = lambda share: -4.0 * share * (1 - share) * 14
    out.add(tube([(110 * at / 8, 0, drop(at / 8)) for at in range(9)], 0.45, 3, WHITE, closed=False))
    for at in range(many):
        share = (at + 0.5) / many
        x, z = 110 * share, drop(share)
        flag = Solid()
        for x0, x1, z0, z1, color in ((-5, -2.2, 0, -3, RED), (-2.2, -0.8, 0, -7.4, WHITE), (-0.8, 5, 0, -3, RED), (-5, -2.2, -3, -4.4, WHITE), (-0.8, 5, -3, -4.4, WHITE), (-5, -2.2, -4.4, -7.4, RED), (-0.8, 5, -4.4, -7.4, RED)):
            a, b, c, e = (flag.corner(*place) for place in ((x0, 0, z0), (x1, 0, z0), (x1, 0, z1), (x0, 0, z1)))
            flag.quad(a, b, c, e, color)
        out.add(flag.move(x, 0.2, z))
    return out


def solids():
    side, hoops = staves()
    out = {"town_square": square().pieces(260), "staves": side, "hoops": hoops.pieces(500), "inside": sweets().pieces(500)}
    for at in range(5):
        out[f"town_{at}"] = town(at).pieces(200)
        out[f"sweet_{at}"] = sweet(SWEETS[at], at)
    for at in range(3):
        out[f"plank_{at}"] = plank(at)
    out["plank_worn"], out["plank_bad"], out["plank_half"] = worn(0), worn(1), half()
    out["club"], out["twigs"], out["lamp_post"], out["bale"], out["flags_dk"] = club(), twigs(), lamp_post(), bale(), flags()
    out["bough"] = box(300, 13, 13, "#7a5240", 2).add(box(300, 9, 3, "#dfe5ee", 1).move(0, 0, 7.4))
    return out
