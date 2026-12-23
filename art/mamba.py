"""Mamba: the yard of a school in South Africa, with jacarandas in flower.

The square is HALF of src/mamba.rs, 150 by 102 each way from the middle.
"""
from kit import *
from nature import round_tree, tuft

EARTH = alike("#b9703f", "#b26a3b", "#c07745")
VELD = alike("#b39a4e", "#aa9148", "#bca456", "#a3954a")
PATH = "#bd8f58"
WALL, BAND, ROOF = "#efcf86", "#b5493a", "#3f86ae"


def yard():
    def color(x, y):
        # The swept earth ends in an uneven edge.
        far = max(abs(x) / 212, abs(y - 6) / 150)
        edge = 1 + 0.09 * math.sin(x * 0.05) + 0.07 * math.sin(y * 0.08 + x * 0.02)
        if far < edge:
            return EARTH[int(abs(math.sin(x * 0.031 + y * 0.027) * 2.9)) % 3]
        # A worn path to the school's doors.
        if y < -120 and abs(x + 60 + 12 * math.sin(y * 0.04)) < 26:
            return PATH
        return VELD[int(abs(math.sin(x * 0.023 + y * 0.041) + math.sin(x * 0.011)) * 2.2) % 4]
    out = ground(-640, 640, -520, 250, 30, lambda x, y: -0.15, color, 21, 0.3, 2)
    return out


def lines():
    """The chalk, swept by hand and a little uneven."""
    out, dice = Solid(), Dice(3)
    for (x0, y0), (x1, y1) in (((-152, -102), (152, -102)), ((-152, 102), (152, 102)), ((-150, -104), (-150, 104)), ((150, -104), (150, 104))):
        many = 8
        rows = []
        for at in range(many + 1):
            share = at / many
            x, y, half = x0 + (x1 - x0) * share, y0 + (y1 - y0) * share, 2.3 + dice.between(-0.5, 0.5)
            along_x = y0 == y1
            rows.append((out.corner(x, y - half, 0.45) if along_x else out.corner(x - half, y, 0.45), out.corner(x, y + half, 0.45) if along_x else out.corner(x + half, y, 0.45)))
        for (a, b), (c, e) in zip(rows, rows[1:]):
            out.quad(a, c, e, b, "#efe4cb")
    return out


def hopscotch():
    out = Solid()
    for at in range(7):
        x = -198 + (0 if at % 3 else -8)
        for off in ((0,) if at % 3 else (0, 16)):
            for px, py, wx, wy in ((0, -7.5, 16, 1.4), (0, 7.5, 16, 1.4), (-7.5, 0, 1.4, 16), (7.5, 0, 1.4, 16)):
                out.add(box(wx, wy, 0.5, "#efe4cb").move(x + off + px, 60 - at * 15.5 + py, 0.1))
    return out


def school():
    """Classrooms in a row, with a porch, doors and burglar-barred windows."""
    out = box(270, 50, 46, WALL).move(0, 0, 21).add(box(272, 52, 12, BAND).move(0, 0, 4))
    out.add(gable(276, 56, 20, ROOF, WALL, 7).move(0, 0, 44))
    for at in range(18):
        out.add(box(1.4, 33, 1.2, "#5fa0c2").turn("x", -0.62).move(-132 + at * 15.5, 17.4, 53.5))
    for at in range(5):
        x = -108 + at * 54
        out.add(box(15, 3, 30, "#2f6f8a", 0.8).move(x - 14, 25.6, 14), ball(1.0, "#f0b92e", 5, 3).move(x - 9.5, 27.6, 14))
        out.add(box(21, 3, 14, "#e4d6b8", 0.8).move(x + 10, 25.6, 25), box(17, 3.6, 10.4, "#4a6f8c").move(x + 10, 25.6, 25))
        for bar in (-4, 0, 4):
            out.add(box(0.9, 4.4, 10.4, "#e4d6b8").move(x + 10 + bar, 25.6, 25))
    for at in range(6):
        out.add(tube([(-131 + at * 52.4, 38, 0), (-131 + at * 52.4, 38, 38)], 1.7, 6, "#e4d6b8"))
    out.add(box(278, 17, 2.4, ROOF).turn("x", -0.24).move(0, 33, 40), box(280, 18, 3, "#c9b08a").move(0, 34, 0.6))
    return out


def tank():
    """A green tank for the rain."""
    out = lathe([(15, 0), (15, 8), (15.8, 9), (15, 10), (15, 18), (15.8, 19), (15, 20), (15, 29), (11, 34), (4, 36), (0, 36)], 12, ["#3f8a5c", "#357a50", "#357a50"] * 4)
    return out.add(box(38, 36, 7, "#b0a898", 1).move(0, 0, -2))


def climber():
    """A dome of bars to climb."""
    out, colors = Solid(), ["#cf4038", "#f0b92e", "#3a76dc", "#5b9647"]
    rows = [(27, 0), (25, 13), (17, 24), (0, 30)]
    for at in range(8):
        a, b = TAU * at / 8, TAU * (at + 1) / 8
        places = [(r * math.cos(a), r * math.sin(a), z) for r, z in rows]
        out.add(tube(places, 1.1, 4, colors[at % 4], closed=False))
        for r, z in rows[1:3]:
            out.add(tube([(r * math.cos(a), r * math.sin(a), z), (r * math.cos(b), r * math.sin(b), z)], 0.9, 4, "#e4d6b8", closed=False))
    return out


def tires():
    """Old tires, painted and dug in by half."""
    out, colors = Solid(), ["#cf4038", "#f0b92e", "#3a76dc", "#e4d6b8", "#5b9647", "#ee8230", "#8850d0"]
    for at in range(7):
        ring = [(12 * math.cos(math.pi * k / 7), 0, 12 * math.sin(math.pi * k / 7)) for k in range(8)]
        out.add(tube(ring, 3.4, 6, colors[at], closed=False).turn("z", 0.12 * (-1) ** at).move(0, at * 19, -1))
    return out


def hoop():
    out = tube([(0, 0, -2), (0, 0, 60)], [2, 1.6], 7, "#e4d6b8").add(lathe([(8, -4), (11, -4), (9, 1), (7, 1)], 10, "#6a707f"))
    ring = [(9 + 7 * math.cos(TAU * k / 10), 7 * math.sin(TAU * k / 10), 58) for k in range(11)]
    out.add(tube(ring, 0.8, 4, "#cf4038", closed=False))
    for k in range(10):
        a = TAU * k / 10
        out.add(tube([(9 + 7 * math.cos(a), 7 * math.sin(a), 57.5), (9 + 4.4 * math.cos(a + 0.3), 4.4 * math.sin(a + 0.3), 46)], 0.3, 3, "#efe4cb", closed=False))
    return out


def thorn(seed):
    """An acacia: a flat crown on branches that fork."""
    dice = Dice(seed)
    out = tube([(0, 0, -2), (3, 0, 24), (0, 0, 40)], [4.4, 3.4, 2.4], 6, "#7a5240")
    for at in range(5):
        angle, far = TAU * at / 5 + dice.between(-0.2, 0.2), dice.between(26, 36)
        x, y, z = far * math.cos(angle), far * math.sin(angle), dice.between(55, 63)
        out.add(tube([(2, 0, 28), (x * 0.5, y * 0.5, 46), (x, y, z)], [2.0, 1.5, 0.8], 4, "#7a5240", closed=False))
        out.add(ball(dice.between(21, 28), dice.pick(["#7fa048", "#8fae52", "#6f9444"]), 8, 4, 0.24).rough(seed + at, 1.6).move(x, y, z + 3))
    out.add(ball(29, "#98b858", 9, 4, 0.24).rough(seed, 1.6).move(0, 0, 66))
    return out.dappled(seed, 3)


def solids():
    return {
        "mamba_yard": yard().pieces(260),
        "mamba_lines": lines(),
        "hopscotch": hopscotch().pieces(300),
        "school": school().pieces(150),
        "tank": tank(),
        "climber": climber(),
        "tires": tires().pieces(400),
        "hoop": hoop(),
        "thorn_a": thorn(4),
        "thorn_b": thorn(9),
        "jacaranda": round_tree(6, 72, 42, ["#9a70d8", "#ab84e2", "#8a62cc"], "#7a5a50", 5, 0.62),
        "petals": blot(44, 0, "#b79ae0", 6, 12, 0.3),
        "dry": tuft("#e0cb74", 3, 6, 7.5),
    }
