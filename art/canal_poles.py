"""Canal poles: a wide canal in Friesland, with a mill, a farm and its cows.

Drawn with the canal's banks at x = 0 and x = 1120, which are FAR in
src/canal_poles.rs. The water is at z = -10.
"""
from kit import *
from nature import flower, round_tree, tuft, water

GREENS = alike("#5f9a47", "#558f43", "#69a54e")
BRICK, BRICK_TOO, WHITE = "#b5563f", "#a24b39", "#e4dcc8"


def poles():
    """A pole in two lengths that slide over each other, as the poles are of
    any length from 104 to 128, in its four looks."""
    out = {}
    for name, wood, dark, thick, shine in (("plain", "#d8b070", "#c69a5c", 2.0, False), ("used", "#94704e", "#836245", 2.0, False), ("meant", "#f3e0ae", "#e8cf94", 2.9, True), ("now", "#ffd21f", "#ffb700", 3.1, True)):
        low = lathe([(thick * 1.25, 0), (thick, 4), (thick, 20), (thick, 40), (thick, 60)], 7, [dark, wood, dark, wood])
        red, pale = ("#cf4038", WHITE) if name != "used" else ("#a8483c", "#bfae92")
        high = lathe([(thick * 0.93, -72), (thick * 0.93, -48), (thick * 0.9, -26), (thick * 0.9, -18), (thick * 0.9, -12), (thick * 0.9, -6), (thick * 1.15, 0), (0, 2.2)], 7, [wood, dark, wood, red, pale, red, red])
        for solid in (low, high):
            solid.faces = [(a, b, c, color, lift, shine) for a, b, c, color, lift, _ in solid.faces]
        out[f"pole_{name}_low"], out[f"pole_{name}_high"] = low, high
    return out


def mill():
    """A smock mill of thatch on a brick foot. Its sails turn on their own."""
    out = lathe([(27, -2), (26, 26)], 8, [BRICK], math.pi / 8)
    out.add(lathe([(34, 24), (34, 27)], 8, "#c99a62", math.pi / 8))
    for at in range(8):
        a = TAU * at / 8 + math.pi / 8
        b = a + TAU / 8
        out.add(tube([(33 * math.cos(a), 33 * math.sin(a), 27), (33 * math.cos(a), 33 * math.sin(a), 35)], 0.9, 4, WHITE))
        out.add(tube([(33 * math.cos(a), 33 * math.sin(a), 34), (33 * math.cos(b), 33 * math.sin(b), 34)], 0.8, 4, WHITE))
    out.add(lathe([(23, 26), (21.5, 42), (17, 72), (15, 88)], 8, ["#8c6a50", "#9a765a", "#8c6a50"], math.pi / 8).dappled(3, 3))
    out.add(lathe([(17, 86), (18, 92), (13, 102), (0, 107)], 8, [WHITE, "#3f7a5c", "#4a8a68"], math.pi / 8))
    out.add(box(12, 3, 20, "#3f7a5c", 0.8).move(0, 25.5, 10), box(8, 3, 9, WHITE, 0.8).move(0, 21, 46), box(5, 3.4, 6, "#3a5a70").move(0, 21, 46))
    return out


def sails():
    """Four sails in the x and z plane round (0, 0, 0), facing +y."""
    out = ball(4.4, "#cf4038", 7, 4).add(tube([(0, -14, 0), (0, 0, 0)], 2.4, 6, "#6a4a3a"))
    for at in range(4):
        sail = box(66, 1.8, 2.4, "#7a5240").move(33, 1, 0)
        for rib in range(4):
            sail.add(box(1.2, 1, 11.5, WHITE).move(20 + rib * 14, 1.4, 5.5))
        sail.add(box(50, 1, 1.2, WHITE).move(40, 1.4, 11))
        sail.add(box(49, 0.6, 7.5, "#e9dcb8" if at % 2 else "#e2d0a4").move(40, 0.6, 6.2))
        out.add(sail.turn("y", TAU * at / 4))
    return out


def farm():
    """A farm of the country: a low house in front of one great roof."""
    out = box(110, 74, 24, BRICK).move(0, 0, 11).add(hip(110, 74, 54, "#c0633f", 5, 0.32).move(0, 0, 23).dappled(2, 3))
    out.add(box(46, 48, 26, BRICK_TOO).move(-74, 6, 12), gable(48, 46, 24, "#4a5568", BRICK_TOO, 2).turn("z", math.pi / 2).move(-74, 6, 25))
    out.add(box(7, 7, 14, BRICK_TOO).move(-74, -6, 50))
    for x in (-86, -62):
        out.add(box(10, 2, 13, WHITE, 0.6).move(x, 30.4, 14), box(6.6, 2.6, 9.4, "#4a6f8c").move(x, 30.4, 14))
    out.add(box(8, 2.4, 9, WHITE, 0.6).move(-74, 30.6, 34), box(26, 2, 21, "#3f7a5c", 0.8).move(18, 37.6, 9.5), box(1.4, 2.6, 21, WHITE).move(18, 37.6, 9.5))
    for x in (-32, -14, 44):
        out.add(box(9, 2, 8, WHITE, 0.6).move(x, 37.4, 14), box(5.6, 2.6, 5, "#4a6f8c").move(x, 37.4, 14))
    return out


def cow(seed):
    dice = Dice(seed)
    out = box(19, 9, 9.5, WHITE, 2.4).move(0, 0, 10)
    for at in range(3):
        out.add(ball(dice.between(3.0, 4.2), "#35344a", 6, 3, 0.9).size(1, 0.4, 1).move(-6 + at * 6, 4.2 if at % 2 else -4.2, 11), ball(3.4, "#35344a", 6, 2, 0.25).move(-5 + at * 5.4, dice.between(-2, 2), 14.7))
    for x in (-6.5, 6.5):
        for y in (-2.8, 2.8):
            out.add(tube([(x, y, 6), (x, y, 0)], [1.5, 1.2], 5, WHITE))
    out.add(box(7, 6, 6, "#35344a", 1.6).move(12.5, 0, 9.5), box(3, 5, 3.6, "#eeb4a4", 1.0).move(16.6, 0, 8.3))
    for side in (-1, 1):
        out.add(ball(1.5, "#35344a", 5, 3, 0.6).move(11.4, side * 4.1, 12.2))
    return out


def reeds(seed):
    dice, out = Dice(seed), Solid()
    for at in range(13):
        x, y, tall = dice.between(-11, 11), dice.between(-4, 4), dice.between(15, 26)
        lean = dice.between(-0.14, 0.14)
        a, b, c, tip = out.corner(x - 1, y, -6), out.corner(x + 1, y, -6), out.corner(x, y + 1.4, -6), out.corner(x + lean * tall, y, tall)
        for one, two in ((a, b), (b, c), (c, a)):
            out.face(one, two, tip, dice.pick(["#8fb04a", "#a9bf5a", "#7ba048"]))
        if at % 3 == 0:
            out.add(tube([(x + 2, y, 0), (x + 2, y, tall - 5)], 0.4, 3, "#a9bf5a", closed=False), tube([(x + 2, y, tall - 5), (x + 2, y, tall)], 1.2, 5, "#7a4a32"))
    return out


def duck():
    out = ball(4.4, "#a08468", 8, 5, 0.62).size(1.35, 0.9, 1).move(0, 0, 1.4)
    out.add(ball(2.5, "#2f7a58", 7, 4).move(4.8, 0, 5.6), box(2.6, 1.9, 0.9, "#f0a42e", 0.3).move(7.8, 0, 5.2))
    out.add(lathe([(2.4, 2.8), (2.1, 3.7)], 7, WHITE).move(4.6, 0, 0.2), leaf(5, 3, "#e4dcc8", -0.5, 2, 0.5).turn("z", math.pi).move(-4.4, 0, 2.2))
    for side in (-1, 1):
        out.add(ball(0.5, "#23253a", 4, 2).move(6.2, side * 1.9, 6.3))
    return out


def lily():
    out = Solid()
    for x, y, size, seed in ((0, 0, 6, 1), (9, 4, 4.4, 2), (-7, 6, 4.8, 3), (3, -8, 4, 4)):
        out.add(blot(size, 0.5, "#5fae58" if seed % 2 else "#4f9c52", seed, 8, 0.06).move(x, y, 0))
    return out.add(lathe([(0, 0.6), (2.6, 2.4), (0, 1.6)], 7, "#efb8cc").move(0.5, 0.5, 0))


def polder():
    """A piece of the land behind, 200 along the canal, that fits its like."""
    color = lambda x, y: GREENS[int(abs(math.sin(x * TAU / 200 + y * 0.03) + math.cos(y * 0.021)) * 1.6) % 3]
    out = ground(0, 200, -560, -272, 40, lambda x, y: 0.0, color, 5)
    out.add(ground(0, 200, -272, -256, 20, lambda x, y: 0 if y < -270 else (-6 if y < -258 else -16), "#7d6a4a", 3, 0.0))
    return out


def bank(near, far):
    """The land at one end of the canal, from x = 0 away to -far."""
    color = lambda x, y: GREENS[int(abs(math.sin(x * 0.03 + y * 0.02) + math.sin(y * 0.05)) * 1.5) % 3]
    out = ground(-far, 0, -270, near, 44, lambda x, y: 0.0, color, 9)
    out.add(ground(-1, 9, -262, near, 26, lambda x, y: 0 if x < 0 else (-5 if x < 8 else -18), "#7d6a4a", 3, 0.0))
    return out


def deck():
    """Boards to jump from, 62 by 220, on posts."""
    out, dice = Solid(), Dice(3)
    for at in range(15):
        out.add(box(66, 13.6, 2.4, dice.pick(["#c99a62", "#bd8d57", "#d3a66e"]), 0.5).move(-29 + dice.between(-1, 1), -102.5 + at * 14.65, -0.6))
    for y in (-100, -35, 35, 100):
        out.add(tube([(1, y, -20), (1, y, 3.5)], 3.2, 7, "#8a6247"))
    return out


def landing():
    out = blot(1, 0.9, "#e6cf96", 5, 16, 0.05).size(46, 112, 1)
    out.add(blot(1, 1.2, "#dcc084", 8, 12, 0.1).size(30, 84, 1).move(-4, 6, 0))
    return out


def solids():
    out = poles()
    out["mill"], out["mill_sails"], out["farm"] = mill().pieces(200), sails(), farm()
    out["cow_a"], out["cow_b"], out["duck"], out["lily"] = cow(2), cow(5), duck(), lily()
    out["reeds_a"], out["reeds_b"] = reeds(1), reeds(4)
    out["poplar"] = round_tree(3, 92, 17, ["#5c9f4c", "#6db054", "#4f9048"], blobs=3, flat=1.9, branch=False)
    out["willow"] = round_tree(7, 62, 40, ["#86b858", "#97c462", "#78aa52"], blobs=5, flat=0.72)
    out["canal"] = water(280, 160, 40, alike("#216c86", "#1d657e", "#26748e", "#216c86"), 11, 0.45).turn("z", -math.pi / 2)
    out["polder"] = polder().pieces(110)
    out["bank_from"], out["bank_to"] = bank(330, 420).pieces(300), bank(330, 420).turn("z", math.pi).move(0, 60, 0).pieces(300)
    out["deck"], out["landing"] = deck().pieces(400), landing()
    out["clover"] = flower("#e4dcc8", tall=3.6)
    out["meadow"] = tuft("#8cc05c", 5, 5, 5.0)
    out["sheet"] = box(3, 96, 13, "#3a76dc", 0.6)
    fence = Solid()
    for x in (0, 40, 80):
        fence.add(box(3, 3, 15, WHITE, 0.6).move(x, 0, 6.5))
    out["fence"] = fence.add(box(84, 1.6, 2.6, WHITE).move(40, 0, 11), box(84, 1.6, 2.6, WHITE).move(40, 0, 5.5))
    return out
