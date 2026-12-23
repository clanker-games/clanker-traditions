"""Haka pei: a green volcano over the sea on Rapa Nui, for the Tapati festival.

No statue stands anywhere on it, and nobody wears body paint: see
docs/rounds/haka-pei.md. What lies on the slope is drawn as on level ground,
x across and -y down the hill, and the game lays it along the slope.
"""
from kit import *
from nature import banana, bunting, cloud, flower, tuft

LAVA = alike("#5d4a56", "#6d5862", "#524250", "#7a6468")


def sled():
    """Two banana trunks, lashed together, with stakes to hold on by. It is as
    long and as wide as SLED in src/haka_pei.rs."""
    out = Solid()
    skins = ["#b7b455", "#cbbf62", "#a4ab4e", "#d2c56e", "#b0ad54"]
    for side in (-1, 1):
        trunk = lathe([(2.6, -17), (3.5, -15.5), (3.7, -7), (3.6, 1), (3.5, 9), (3.3, 16), (2.8, 17)], 8, lambda band, at: skins[(band * 2 + at // 2) % 5])
        for z in (-17, 17):
            for radius, color in ((2.4, "#efe6b4"),):
                trunk.add(lathe([(radius, 0), (0, 0.3)], 7, color, closed=False).size(1, 1, math.copysign(1, z)).move(0, 0, z))
        out.add(trunk.turn("x", math.pi / 2).move(side * 3.9, 0, 3.7))
    for y in (-10.5, 7.5):
        for off in (-1.1, 1.1):
            out.add(box(15.2, 1.5, 7.8, "#d9b878").move(0, y + off, 3.7))
    for side in (-1, 1):
        out.add(tube([(side * 7.4, -5, 3), (side * 8.2, -5, 9.5)], 0.9, 5, "#8a5a3c"))
    return out


def wall():
    """A dry wall of lava stones along the edge: 32 wide, 78 long."""
    out, dice = box(30, 78, 10, "#5b5a48").move(0, 0, 0), Dice(9)
    for row in range(4):
        for spot in range(3):
            size = dice.between(8.0, 11.0)
            out.add(stone(size, dice.pick(LAVA), row * 5 + spot, 0.85, 5).move((spot - 1) * 10 + dice.between(-2, 2), -31 + row * 20.6 + dice.between(-2, 2), 2.5))
    # What is in the ground is not drawn.
    out.faces = [face for face in out.faces if max(out.corners[at][2] for at in face[:3]) > -1]
    return out


def islet(seed, wide, tall):
    dice = Dice(seed)
    return lathe([(wide, 0), (wide * 0.8, tall * 0.35), (wide * 0.5, tall * 0.7), (wide * 0.18, tall * 0.95), (0, tall)], 9, ["#6a5a62", "#7a6a68", "#7f8f5a", "#8fa862"]).rough(seed, wide * 0.09).dappled(seed, 3)


def solids():
    out = {"sled": sled(), "lava_wall": wall(), "banana": banana(4)}
    out["lava_rock"] = lathe([(10.8, 0), (12, 3), (9, 7.6), (0, 10.4)], 8, ["#54444f", "#6a5660", "#8a7478"]).rough(5, 1.5).dappled(3, 3)
    out["tuft_a"], out["tuft_b"] = tuft("#a5cc5c", 2, 6, 7.0), tuft("#7fb450", 6, 5, 5.5)
    out["tuft_wet"] = tuft("#3f8f62", 6, 5, 5.0)
    out["flower_a"], out["flower_b"] = flower("#e2503f"), flower("#e8dfc6")
    for at, color in enumerate(alike("#5b9647", "#548c43", "#669f4b")):
        out[f"patch_{at}"] = blot(30 + at * 6, 0, color, at + 3, 9, 0.22, 0.7)
    # The wet way: a shine and a streak on it.
    out["shine_a"] = slab([(-1.4, -13), (0.6, -14), (1.5, 2), (0.6, 13), (-1.0, 11)], 0.5, "#8ad0b4")
    out["islet_a"], out["islet_b"] = islet(3, 60, 90), islet(8, 85, 46)
    out["cloud_a"], out["cloud_b"] = cloud(2, 260), cloud(5, 180)
    out["crater"] = ground(-500, 500, -300, 300, 100, lambda x, y: 170 * max(0, 1 - math.hypot(x / 480, y / 290)) - (60 * max(0, 1 - math.hypot(x / 130, y / 90))), lambda x, y: "#6f9a56" if math.hypot(x / 480, y / 290) > 0.4 else "#8a8a5c", 4)
    pole = tube([(0, 0, -2), (0, 0, 46)], [1.6, 1.1], 6, "#d9b878").add(ball(1.9, "#cf4038", 6, 4).move(0, 0, 47))
    for at, color in enumerate(["#cf4038", "#f0b92e"]):
        flag = pole.copy()
        a, b, c = (flag.corner(*place) for place in ((0, 0, 45), (0, 0, 29), (24, 2, 37)))
        flag.face(a, b, c, color)
        out[f"pennant_{at}"] = flag
    out["festoon"] = bunting(150, 18, ["#cf4038", "#e4d6b8", "#f0b92e", "#e4d6b8"], many=14, tall=10, wide=8)
    return out
