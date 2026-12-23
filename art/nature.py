"""Trees, stones, water and grass that more than one round uses."""
from kit import *


def pine(seed, tall=80.0, wide=22.0, dark="#2f7050", light="#4a9460"):
    """Four skirts of branches with ragged hems, on a trunk."""
    dice = Dice(seed)
    out = tube([(0, 0, -2), (0, 0, tall * 0.3)], [tall * 0.055, tall * 0.045], 6, "#6d4536")
    tiers = 4
    for tier in range(tiers):
        low, high = tall * (0.16 + 0.2 * tier), tall * (0.5 + 0.17 * tier)
        radius = wide * (1 - 0.21 * tier)
        sides, hem = 8, []
        top = out.corner(0, 0, min(high, tall))
        under = out.corner(0, 0, low + tall * 0.05)
        turned = dice.between(0, TAU)
        for side in range(sides * 2):
            far = radius * (dice.between(0.92, 1.08) if side % 2 == 0 else dice.between(0.7, 0.8))
            angle = TAU * side / sides / 2 + turned
            drop = 0 if side % 2 == 0 else tall * 0.035
            hem.append(out.corner(far * math.cos(angle), far * math.sin(angle), low + drop))
        shade = mix(dark, light, tier / 3)
        for side in range(sides * 2):
            after = (side + 1) % (sides * 2)
            out.face(hem[side], hem[after], top, shade, round(dice.between(-3, 3)))
            out.face(hem[side], hem[after], under, mix(dark, "#1c3a4a", 0.4))
    return out


def round_tree(seed, tall, wide, leaves, trunk="#7a5240", blobs=4, flat=0.8, branch=True):
    """A crown of a few round clouds of leaves, for any tree but a pine."""
    dice = Dice(seed)
    out = tube([(0, 0, -2), (tall * 0.02, 0, tall * 0.3), (0, 0, tall * 0.62)], [tall * 0.055, tall * 0.04, tall * 0.03], 6, trunk)
    out.add(ball(wide * 0.62, dice.pick(leaves), 8, 5, flat).rough(seed, wide * 0.05).move(0, 0, tall * 0.72))
    for blob in range(blobs):
        angle = TAU * blob / blobs + dice.between(-0.3, 0.3)
        far, size = wide * dice.between(0.42, 0.55), wide * dice.between(0.36, 0.48)
        high = tall * dice.between(0.58, 0.72)
        out.add(ball(size, dice.pick(leaves), 7, 4, flat).rough(seed + blob, wide * 0.04).move(far * math.cos(angle), far * math.sin(angle), high))
        if branch:
            out.add(tube([(0, 0, tall * 0.4), (far * 0.7 * math.cos(angle), far * 0.7 * math.sin(angle), high)], [tall * 0.022, tall * 0.012], 4, trunk, closed=False))
    return out.dappled(seed, 3)


def palm(seed, tall=74.0, leaves="#4c9a4e", under="#3a7c48", trunk="#a57c57"):
    dice = Dice(seed)
    lean = dice.between(-0.16, 0.16)
    path = [(lean * tall * (at / 5) ** 2, 0, tall * at / 5) for at in range(6)]
    out = tube(path, [4.6, 3.4, 3.0, 2.7, 2.5, 2.8], 7, [trunk, mix(trunk, "#6a4a3a", 0.35)] * 2 + [trunk])
    x, _, z = path[-1]
    for at in range(8):
        frond = leaf(dice.between(33, 40), 11, leaves if at % 2 else mix(leaves, "#b9d45a", 0.3), 1.15, 4, 0.55, under)
        out.add(frond.turn("z", TAU * at / 8 + dice.between(-0.2, 0.2)).move(x, 0, z))
    for at in range(3):
        out.add(ball(2.9, "#8a5a34", 6, 4).move(x + 3 * math.cos(at * 2.1), 3 * math.sin(at * 2.1), z - 2.5))
    return out


def tuft(color, seed, many=5, tall=6.0, spread=2.6):
    dice, out = Dice(seed), Solid()
    for at in range(many):
        angle = TAU * at / many + dice.between(-0.3, 0.3)
        s, k = math.sin(angle), math.cos(angle)
        high, far = tall * dice.between(0.7, 1.1), spread * dice.between(0.8, 1.3)
        a = out.corner(k * 0.3 - s * 1.0, s * 0.3 + k * 1.0, -0.5)
        b = out.corner(k * 0.3 + s * 1.0, s * 0.3 - k * 1.0, -0.5)
        c = out.corner(k * 1.7, s * 1.7, -0.5)
        tip = out.corner(k * far, s * far, high)
        for one, two in ((a, b), (b, c), (c, a)):
            out.face(one, two, tip, color, round(dice.between(-3, 4)))
    return out


def flower(petals, heart="#f6c93c", stalk="#5b9a48", tall=5.0):
    out = tube([(0, 0, -0.5), (0, 0, tall)], 0.4, 3, stalk, closed=False)
    out.add(lathe([(0, tall - 0.5), (2.1, tall + 0.6), (0, tall + 0.5)], 6, petals))
    return out.add(ball(0.8, heart, 5, 3).move(0, 0, tall + 0.7))


def water(half, period, step, colors, seed, swell=0.9):
    """A strip of water with small waves, `half` to each side, that meets
    itself again every `period` along y."""
    out, dice = Solid(), Dice(seed)
    across, deep = round(half * 2 / step), round(period / step)
    spots = [[(dice.between(-0.3, 0.3) * step, dice.between(-0.3, 0.3) * step, dice.between(-swell, swell)) for _ in range(across + 1)] for _ in range(deep)]
    rows = []
    for row in range(deep + 1):
        line = []
        for spot in range(across + 1):
            dx, dy, dz = spots[row % deep][spot]
            line.append(out.corner(-half + spot * step + dx, row * step + dy, dz))
        rows.append(line)
    for row in range(deep):
        for spot in range(across):
            a, b, c, e = rows[row][spot], rows[row][spot + 1], rows[row + 1][spot + 1], rows[row + 1][spot]
            for half_ in (((a, b, c), (a, c, e)) if (row + spot) % 2 else ((a, b, e), (b, c, e))):
                out.face(*half_, dice.pick(colors), round(dice.between(-2, 2)))
    return out


def foam(long, wide, seed, color="#eefaff"):
    """A lick of white on the water, along y."""
    dice = Dice(seed)
    outline = [(-wide * 0.2, -long / 2), (wide * 0.35, -long * 0.3), (wide * 0.5, dice.between(-0.1, 0.1) * long), (wide * 0.2, long * 0.36), (-wide * 0.15, long / 2), (-wide * 0.5, long * 0.12)]
    return slab(outline, 0.7, color)


def cloud(seed, wide):
    dice, out = Dice(seed), Solid()
    for at in range(4):
        out.add(ball(wide * dice.between(0.2, 0.32), "#fbf8f2", 8, 4, 0.62).move(wide * (at - 1.5) * 0.26, wide * dice.between(-0.08, 0.08), wide * dice.between(0, 0.07)))
    return out


def bunting(long, sag, colors, seed=1, many=None, tall=7.0, wide=5.6):
    """Little flags on a string along +x, from (0, 0, 0) to (`long`, 0, 0)."""
    out, many = Solid(), many or round(long / 9)
    drop = lambda share: -sag * 4 * share * (1 - share)
    path = [(long * at / 8, 0, drop(at / 8)) for at in range(9)]
    out.add(tube(path, 0.4, 3, "#f4ead2", closed=False))
    for at in range(many):
        share = (at + 0.5) / many
        x, z = long * share, drop(share)
        a, b, c = out.corner(x - wide / 2, 0, z), out.corner(x + wide / 2, 0, z), out.corner(x, 0.8, z - tall)
        out.face(a, b, c, colors[at % len(colors)])
    return out


def banana(seed, tall=34.0, fruit=True):
    """A banana plant: a banded stem and great leaves."""
    dice = Dice(seed)
    out = tube([(0, 0, -2), (0.6, 0, tall * 0.3), (0, 0, tall * 0.62), (0.4, 0, tall * 0.78)], [4.2, 3.6, 3.0, 2.2], 7, ["#8f9b4c", "#a7b05a", "#93b04e"])
    for at in range(7):
        frond = leaf(dice.between(27, 36), 13, dice.pick(["#5fae4a", "#74bd52", "#4f9c48"]), 1.0, 4, 1.0, "#4a8c44")
        out.add(frond.turn("z", TAU * at / 7 + dice.between(-0.25, 0.25)).move(0, 0, tall * 0.74))
    if fruit:
        for at in range(6):
            angle = TAU * at / 6
            out.add(tube([(5.6, 0, tall * 0.62), (7.4, 0, tall * 0.55), (7.2, 0, tall * 0.46)], [0.9, 1.3, 0.5], 4, "#f3cf3e").move(-5.8, 0, 0).turn("z", angle).move(5.6, 0, 0))
    return out
