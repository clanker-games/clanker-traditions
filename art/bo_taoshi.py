"""Bo-taoshi: the sports day of a school in Japan, under cherry trees.

The poles are POLE of src/bo_taoshi.rs tall, 84, and the field HALF, 172 by 78.
"""
from kit import *
from nature import round_tree

SAND = alike("#c3a271", "#bb9a6a", "#caa979")
GRASS = alike("#5b9647", "#538c42", "#669f4d")
WHITE, GLASS = "#ddd9cf", "#4a7fa6"
RED = "#cf4038"


def field():
    def color(x, y):
        edge = 1 + 0.03 * math.sin(x * 0.07) + 0.03 * math.sin(y * 0.09 + x * 0.03)
        if max(abs(x) / 214, abs(y - 4) / 112) < edge:
            return SAND[int(abs(math.sin(x * 0.027 + y * 0.041)) * 2.99) % 3]
        if -262 < y < -238:
            return "#b9a78c"
        return GRASS[int(abs(math.sin(x * 0.021 + y * 0.033) + math.sin(x * 0.013)) * 1.7) % 3]
    return ground(-520, 520, -430, 190, 27, lambda x, y: -0.2, color, 17, 0.3, 2)


def chalk(out, x0, y0, x1, y1, wide, dice):
    many = max(round(math.hypot(x1 - x0, y1 - y0) / 45), 1)
    rows = []
    for at in range(many + 1):
        x, y = x0 + (x1 - x0) * at / many, y0 + (y1 - y0) * at / many
        half = wide / 2 * dice.between(0.8, 1.2)
        rows.append((out.corner(x, y - half, 0.4), out.corner(x, y + half, 0.4)) if y0 == y1 else (out.corner(x - half, y, 0.4), out.corner(x + half, y, 0.4)))
    for (a, b), (c, e) in zip(rows, rows[1:]):
        out.quad(a, c, e, b, "#ece4d2")


def lines():
    out, dice = Solid(), Dice(6)
    for side in (-1, 1):
        chalk(out, -180, side * 84, 180, side * 84, 3, dice)
        chalk(out, side * 178, -85, side * 178, 85, 3, dice)
        for edge in (-1, 1):
            chalk(out, side * 100 - 35, edge * 34, side * 100 + 35, edge * 34, 2.4, dice)
            chalk(out, side * 100 + edge * 34, -35, side * 100 + edge * 34, 35, 2.4, dice)
    chalk(out, 0, -84, 0, 84, 2.4, dice)
    return out


def pole(color, dark):
    """84 tall, bound with cloth where hands hold it, a ball on its top."""
    wood, wood_too = "#d8ac6c", "#c89a5c"
    out = lathe([(4.2, 0), (3.0, 3), (2.7, 14), (2.7, 30), (3.1, 31), (3.1, 41), (2.6, 42), (2.5, 58), (2.5, 72), (3.2, 73), (3.2, 80), (2.6, 81)], 9, [dark, wood_too, wood, dark, color, dark, wood, wood_too, dark, color, dark])
    return out.add(ball(4.2, color, 9, 6).move(0, 0, 84))


def school():
    """Three floors of classrooms round a stair with a clock."""
    out = box(400, 56, 88, WHITE).move(0, 0, 44).add(box(406, 62, 5, "#b9bcc8").move(0, 0, 90), box(402, 58, 5, "#8d93a8").move(0, 0, 2))
    out.add(box(56, 68, 112, "#e6dfd0").move(0, 2, 56), box(62, 74, 5, "#b9bcc8").move(0, 2, 113))
    out.add(lathe([(12, 0), (12, 2)], 16, "#3a4a6c").turn("x", -math.pi / 2).move(0, 36, 92), lathe([(10, 0), (10, 3)], 16, "#efe8d8").turn("x", -math.pi / 2).move(0, 36, 92))
    out.add(box(1.4, 1, 7.6, "#23253a").move(0, 39.6, 95.2), box(5.6, 1, 1.4, "#23253a").move(2.4, 39.6, 92))
    out.add(box(30, 4, 26, GLASS).move(0, 36, 14), box(1.6, 5, 26, WHITE).move(0, 36, 14), box(44, 16, 3, "#8d93a8").move(0, 42, 29))
    for floor in range(3):
        for spot in range(5):
            for side in (-1, 1):
                x = side * (46 + spot * 33)
                out.add(box(25, 2, 15, GLASS).move(x, 28.6, 18 + floor * 28), box(1.4, 3, 15, WHITE).move(x, 28.6, 18 + floor * 28), box(27, 4, 2, "#b9bcc8").move(x, 28.8, 9.4 + floor * 28))
    return out


def tent(color):
    """An awning for those who watch."""
    out = Solid()
    for x in (-32, 32):
        for y in (-15, 15):
            out.add(tube([(x, y, 0), (x, y, 29)], 1.1, 5, "#b9bcc8"))
    out.add(gable(72, 36, 13, "#e6dfd0", WHITE, 1).move(0, 0, 29))
    for at in range(9):
        a, b, c, e = (out.corner(*place) for place in ((-36 + at * 8, 19.2, 28.6), (-28 + at * 8, 19.2, 28.6), (-28 + at * 8, 19.4, 23), (-36 + at * 8, 19.4, 23)))
        out.quad(a, b, c, e, color if at % 2 == 0 else "#e6dfd0")
    out.add(box(58, 8, 2, "#c99a62").move(0, 2, 9), box(56, 1.6, 8, "#8a6247").move(0, 2, 4))
    return out


def drum():
    """A great drum on its stand."""
    out = lathe([(10, -12), (13, -5), (13.6, 0), (13, 5), (10, 12)], 14, ["#a8483c", "#b5533f", "#b5533f", "#a8483c"]).turn("x", math.pi / 2)
    for side in (-1, 1):
        out.add(lathe([(10.6, 0), (10.8, 0.9), (9.6, 1.2), (0, 1.3)], 14, ["#3a3448", "#3a3448", "#ecdcb8"]).turn("x", -side * math.pi / 2).move(0, side * 12, 0))
    out.move(0, 0, 22)
    for side in (-1, 1):
        out.add(box(3, 22, 3, "#7a5240").move(side * 11, 0, 7), box(3, 3, 20, "#7a5240").move(side * 12, 0, 9))
    return out.add(box(30, 3, 3, "#7a5240").move(0, 0, 6))


def flags():
    """Flags of many colors on a line, 170 long."""
    colors = [RED, "#e6dfd0", "#3a76dc", "#f0b92e", "#5b9647", "#e6dfd0", "#ec70a8", "#ee8230"]
    out, many = Solid(), 13
    drop = lambda share: -4.0 * share * (1 - share) * 16
    out.add(tube([(170 * at / 8, 0, drop(at / 8)) for at in range(9)], 0.45, 3, "#ece4d2", closed=False))
    for at in range(many):
        share = (at + 0.5) / many
        x, z = 170 * share, drop(share)
        a, b, c, e = (out.corner(*place) for place in ((x - 4.6, 0, z), (x + 4.6, 0, z), (x + 4.6, 0.8, z - 6.6), (x - 4.6, 0.8, z - 6.6)))
        out.quad(a, b, c, e, colors[at % 8])
    return out


def solids():
    blossom = alike("#eba6bc", "#f0b2c6", "#e498b1")
    return {
        "field": field().pieces(230),
        "field_lines": lines(),
        "goal_pole_0": pole(RED, "#a8322f"),
        "goal_pole_1": pole("#e8e2d2", "#9aa0b4"),
        "school_jp": school().pieces(130),
        "tent_0": tent(RED),
        "tent_1": tent("#3a76dc"),
        "taiko": drum(),
        "flags_jp": flags(),
        "mast": tube([(0, 0, -1), (0, 0, 74)], [2.0, 1.4], 6, "#e6dfd0").add(ball(2.6, "#f0b92e", 6, 4).move(0, 0, 75)),
        "cherry_a": round_tree(5, 66, 40, blossom, "#6a4a48", 5, 0.72),
        "cherry_b": round_tree(12, 58, 36, blossom, "#6a4a48", 4, 0.75),
        "fallen": blot(26, 0, "#dd9db3", 9, 12, 0.32),
        "petal": slab([(-1.2, 0), (0, -0.8), (1.3, 0), (0, 0.8)], 0.25, "#f2b6c8"),
    }
