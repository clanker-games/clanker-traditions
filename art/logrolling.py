"""Logrolling: a river of the north woods on the day of a roleo.

The log's radius and length are LOG_RADIUS and LOG_LENGTH of src/logrolling.rs,
and a test holds the two together. The water is at 0 here, WATER there.
"""
from kit import *
from nature import bunting, foam, pine, water

RADIUS, LENGTH, SIDES, RINGS = 36.0, 200.0, 24, 8
BARK = alike("#7a4c36", "#8c5a3d", "#6c4232", "#955f42")
PEELED = ["#dda95f", "#e6b973"]
RED = "#cf4038"


def log():
    """Along the upright axis, so it is the physics' cylinder; the game lays
    it down. Stripes with the bark off show how it turns."""
    corners = Solid()
    at = {}
    dice = Dice(4)
    for ring in range(RINGS + 1):
        for side in range(SIDES):
            angle = TAU * (side + (0.25 if ring % 2 else -0.05) * (0 < ring < RINGS)) / SIDES
            at[ring, side] = corners.corner(RADIUS * math.cos(angle), RADIUS * math.sin(angle), LENGTH * (ring / RINGS - 0.5))
    for ring in range(RINGS):
        for side in range(SIDES):
            after = (side + 1) % SIDES
            if ring in (0, RINGS - 1):
                color = RED if (side // 2) % 2 else "#e4d6b8"
            elif side in (0, 1, 8, 9, 16, 17):
                color = PEELED[(ring + side) % 2]
            elif side in (2, 23, 7, 10, 18, 15) and dice.unit() < 0.45:
                color = PEELED[0]
            else:
                color = dice.pick(BARK)
            corners.quad(at[ring, side], at[ring, after], at[ring + 1, after], at[ring + 1, side], color, round(dice.between(-2, 2)))
    return corners


def log_ends():
    out = Solid()
    for end in (-1, 1):
        z = end * LENGTH / 2
        rings = [(36.0, "#6c4232"), (32.5, "#e2b679"), (24.0, "#f0d3a0"), (15.0, "#d9a868"), (7.0, "#c08850")]
        rows = [[out.corner(r * math.cos(TAU * s / 24), r * math.sin(TAU * s / 24), z) for s in range(24)] for r, _ in rings]
        middle = out.corner(0, 0, z)
        for band, (_, color) in enumerate(rings):
            for side in range(24):
                after = (side + 1) % 24
                if band + 1 < len(rings):
                    out.quad(rows[band][side], rows[band][after], rows[band + 1][after], rows[band + 1][side], color)
                else:
                    out.face(rows[band][side], rows[band][after], middle, color)
    return out


def timber(long=70.0, radius=6.0):
    """A felled log that lies along x."""
    out = lathe([(radius * 0.96, -long / 2), (radius, -long / 6), (radius * 0.94, long / 6), (radius * 0.9, long / 2)], 9, lambda band, side: BARK[(side * 3 + band) % 4], closed=False)
    for z, r in ((-long / 2, 0.96), (long / 2, 0.9)):
        out.add(lathe([(radius * r, z), (radius * 0.45, z + math.copysign(0.3, z)), (0, z + math.copysign(0.3, z))], 9, ["#efcf98", "#d9a868"], closed=False))
    return out.turn("y", math.pi / 2)


def bank():
    """The far bank: a shore of pebbles, grass, a clearing with the crowd's
    benches, a pile of timber, a tent and a canoe."""
    tones = alike("#5f9447", "#568a43", "#699e4c")
    grass = lambda x, y: tones[int(abs(math.sin(x * 0.021 + y * 0.037) + math.sin(x * 0.008)) * 1.5) % 3]
    rise = lambda x, y: 7.0 + max(-y - 14, 0) * 0.07 + 3.0 * math.sin(x * 0.013) + 1.5 * math.sin(x * 0.05 + y * 0.06)
    shore = lambda x, y: 7.0 if y < -13 else (3.0 if y < -4 else -4.0)
    land = ground(-560, 560, -330, -14, 44, rise, grass, 7)
    out = Solid()
    # The shore: a slope of sand, then stones along the water.
    edge = [(-560 + at * 40, rise(-560 + at * 40, -14)) for at in range(29)]
    dice = Dice(12)
    rows = [[], [], []]
    for x, z in edge:
        wander = dice.between(-5, 5)
        rows[0].append(out.corner(x, -14, z))
        rows[1].append(out.corner(x, -3 + wander, 3.0))
        rows[2].append(out.corner(x, 9 + wander, -5.0))
    for at in range(28):
        out.quad(rows[0][at], rows[0][at + 1], rows[1][at + 1], rows[1][at], "#cdb890", round(dice.between(-3, 3)))
        out.quad(rows[1][at], rows[1][at + 1], rows[2][at + 1], rows[2][at], "#a99a86", round(dice.between(-3, 3)))
    for at in range(38):
        size = dice.between(3.0, 9.0)
        out.add(stone(size, dice.pick(["#98a0ae", "#858da0", "#aab0ba", "#9c948e"]), at, sides=6).move(dice.between(-520, 520), dice.between(-4, 9), -1.5))
    # The pile, held by stakes.
    for row, many in enumerate((4, 3, 2)):
        for spot in range(many):
            out.add(timber(78, 8).move(-262, -62 - (spot + row * 0.5) * 16.5, 14.5 + row * 13.6))
    for x in (-292, -232):
        out.add(box(4, 4, 34, "#8d6244").move(x, -52, 20))
    # A canoe, bottom up on the grass.
    hull = tube([(-34, 0, 4), (-26, 0, 7), (0, 0, 8), (26, 0, 7), (34, 0, 4)], [0.6, 6.5, 8.5, 6.5, 0.6], 8, ["#c8493c", "#d9574a", "#d9574a", "#c8493c"], 0.8)
    out.add(hull.turn("z", 0.35).move(262, -40, 5))
    # A tent with its flap open.
    tent = gable(46, 40, 30, "#f0dfb8", "#d9c49a").move(0, 0, 0)
    tent.add(slab([(-4, -8), (4, -8), (0, 9)], 0.6, "#5a4438").turn("x", math.pi / 2).turn("z", math.pi / 2).move(23.4, 0, 9))
    out.add(tent.turn("z", -math.pi / 2 + 0.5).move(210, -118, 13))
    # Benches for those who watch.
    for row in range(3):
        z = 12 + row * 8
        out.add(box(190, 11, 2.4, "#c99058", 0.5).move(-18, -46 - row * 15, z + 1))
        for x in (-100, -45, 10, 64):
            out.add(box(4, 5, z - 4, "#8d6244").move(x, -46 - row * 15, z / 2 + 2))
    # Poles with a string of flags over the shore.
    for at in range(5):
        x = -240 + at * 120
        out.add(tube([(x, -20, 0), (x, -20, 62)], [2.3, 1.8], 6, ["#e4d6b8"]), ball(3.2, RED, 7, 4).move(x, -20, 64))
    return land, out


def solids():
    out = {"log": log(), "log_ends": log_ends(), "timber": timber()}
    out["pine_a"], out["pine_b"], out["pine_c"] = pine(3), pine(8, 96, 24, "#2a6650", "#3f8a62"), pine(14, 62, 21, "#3d7d4e", "#64a860")
    for at in range(3):
        out[f"foam_{at}"] = foam((13, 18, 24)[at], (2.6, 3.4, 4.4)[at], at)
    out["river"] = water(520, 160, 40, alike("#1b6c98", "#186690", "#2073a0", "#1b6c98"), 5, 0.5)
    land, shore = bank()
    out["log_bank"] = land.pieces(300) + shore.pieces(280)
    out["flags"] = bunting(120, 16, ["#d9473a", "#f3c13a", "#e4d6b8", "#4c8fe0"])
    buoy = lathe([(0, -6), (5, -4), (7, 0), (5.5, 4), (3, 7), (1.6, 14), (0, 15)], 9, ["#e4d6b8", "#ee6a3a", "#ee6a3a", "#e4d6b8", "#ee6a3a", "#ee6a3a"])
    out["buoy"] = buoy
    return out
