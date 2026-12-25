"""The players: painted wooden toys, each of a body, a head, a hat, two arms, two
pegs for legs and two boots that src/figure.rs puts together. They face +x and
stand on z = 0. An arm hangs from its own origin, a head and a hat sit on theirs,
and a boot and its peg have theirs at the ankle: the peg goes up into the body,
in which it slides.
"""
from kit import *

CREAM, INK, NAVY, BOOT = "#eaddc0", "#2a2c44", "#4d5c94", "#3f4470"
# Each seat's own color, as COLORS in src/look.rs, then the snake's two greens.
SHIRTS = ["#e2483d", "#3f7fe0", "#f2c230", "#8a4fd0", "#f28a2e", "#35c4b8", "#f07fb4", "#e6e0d0", "#3f9e4a", "#7cc455"]
SKINS = ["#f3c69c", "#dd9f6e", "#b0714a", "#7c4c36"]
GOLD, ROSE = "#f5c63a", "#f07f76"


def body(shirt):
    dark, trim = mix(shirt, "#2a2250", 0.28), CREAM if shirt != SHIRTS[7] else "#d8503c"
    rings = [(3.4, 3.4), (5.3, 3.8), (5.5, 5.2), (5.3, 6.4), (5.05, 7.6), (4.3, 10.4), (2.9, 12.2), (1.6, 12.8)]
    out = lathe(rings, 10, [dark, dark, shirt, trim, shirt, shirt, shirt], math.pi / 10).turn("z", math.pi / 2).size(0.84, 1, 1)
    # Two buttons down the front.
    for high, x in ((9.2, 4.0), (5.1, 4.7)):
        out.add(ball(0.75, trim if high > 6 else GOLD, 6, 3, 1.0, 1.0).size(0.5, 1, 1).move(x, 0, high))
    return out


def arm(shirt):
    dark = mix(shirt, "#2a2250", 0.28)
    out = tube([(0, 0, 0.9), (0, 0, -0.6), (0.2, 0, -3.4), (0.3, 0, -4.4)], [0.9, 1.75, 1.5, 1.75], 7, [shirt, shirt, dark])
    out.add(ball(1.85, CREAM, 7, 4).move(0.45, 0, -5.9))
    return out


def peg():
    return tube([(0, 0, -0.4), (0, 0, 6.2)], [1.75, 2.0], 7, NAVY)


def boot():
    """Its ankle is 1.5 over its sole, as BUILD in src/figure.rs has it."""
    return box(5.6, 3.6, 2.6, BOOT, 0.9).move(0.9, 0, -0.2)


HIGH = 5.4  # the middle of the head over the neck
BACK = -0.24  # how far they look up, since they are seen from above


def head(skin):
    out = ball(6.0, skin, 12, 7, 0.93).move(0, 0, HIGH)
    for side in (-1, 1):
        # Round eyes with a glint, rosy cheeks, and ears.
        eye = ball(1.2, INK, 8, 4, 1.6).size(0.45, 1, 1).move(5.62, 0, 0).turn("z", side * 0.42).move(0, 0, HIGH + 0.1)
        glint = ball(0.42, "#ffffff", 5, 2).move(6.15, -0.35 * side + 0.1, 0.75).turn("z", side * 0.42).move(0, 0, HIGH + 0.1)
        cheek = ball(1.15, mix(skin, ROSE, 0.6), 7, 2, 0.75).size(0.3, 1, 1).move(5.35, 0, 0).turn("z", side * 0.82).move(0, 0, HIGH - 1.7)
        ear = ball(1.25, mix(skin, "#8a3a3a", 0.12), 6, 3).size(0.7, 0.8, 1).move(0, side * 6.0, HIGH - 0.3)
        out.add(eye, glint, cheek, ear)
    out.add(ball(0.85, mix(skin, ROSE, 0.35), 6, 3).move(6.0, 0, HIGH - 1.1))
    # A small smile.
    out.add(box(0.5, 1.9, 0.5, mix(skin, "#6a1f2a", 0.7)).move(5.55, 0, HIGH - 2.55))
    return out.turn("y", BACK)


def cap(color, low=1.3, over=0.55, tall=1.0, sides=12):
    """A cap that fits the head, from `low` over its middle up."""
    radius = 6.0 + over
    rings = []
    for at in range(5):
        angle = math.asin(min(low / radius, 1)) + (math.pi / 2 - math.asin(min(low / radius, 1))) * at / 4
        rings.append((radius * math.cos(angle) if at < 4 else 0, radius * 0.93 * tall * math.sin(angle)))
    return lathe(rings, sides, color).move(0, 0, HIGH)


def hats():
    colors = SHIRTS
    dark = [mix(color, "#2a2250", 0.3) for color in colors]
    rim = lambda color, low, thick=1.5, far=6.75: lathe([(far - 0.6, low - 0.2), (far, low + 0.2), (far, low + thick), (far - 0.7, low + thick + 0.3)], 12, color).move(0, 0, HIGH)
    # A bobble hat.
    bobble = cap(colors[0], 1.9, 0.5, 1.12).add(rim(CREAM, 1.1, 1.7), ball(2.3, CREAM, 8, 5).rough(3, 0.25).move(0, 0, HIGH + 8.0))
    # A cap with a peak.
    peak = slab([(4.0, -4.6), (8.4, -4.2), (10.9, -2.1), (11.3, 0), (10.9, 2.1), (8.4, 4.2), (4.0, 4.6)], 0.9, dark[1]).turn("y", 0.12).move(0, 0, HIGH + 2.6)
    cap_ = cap(colors[1], 1.7, 0.55, 1.05).add(peak, ball(0.9, CREAM, 6, 3).move(0, 0, HIGH + 6.4), ball(1.7, CREAM, 8, 3).size(0.35, 1, 1).move(5.9, 0, HIGH + 4.0))
    # A sun hat.
    straw = lathe([(5.4, 2.1), (9.0, 1.7), (9.3, 2.3), (6.1, 2.8), (5.7, 6.2), (4.4, 7.4), (0, 7.8)], 14, [dark[2], dark[2], colors[2], "#d8503c", colors[2], colors[2]]).move(0, 0, HIGH)
    # A hood with ears.
    hood = cap(colors[3], 0.9, 0.65, 1.04)
    for side in (-1, 1):
        hood.add(lathe([(2.3, 0), (1.9, 2.0), (0, 4.6)], 6, colors[3]).size(0.6, 1, 1).turn("x", -side * 0.42).move(0.4, side * 3.7, HIGH + 4.6))
        hood.add(lathe([(1.3, 0), (0, 2.8)], 5, "#f0a8d8").size(0.35, 1, 1).turn("x", -side * 0.42).move(1.75, side * 3.75, HIGH + 5.3))
    hood.add(rim(dark[3], 0.6, 1.0, 6.85))
    # An acorn's cup, with its stalk and a leaf.
    acorn = lathe([(5.6, 1.7), (7.3, 2.0), (7.2, 3.6), (5.4, 6.0), (2.2, 7.5), (0, 7.8)], 12, [dark[4], dark[4], colors[4], colors[4], colors[4]]).move(0, 0, HIGH)
    acorn.add(tube([(0, 0, 7.2), (-0.3, 0, 9.0), (-1.2, 0, 10.4)], [0.9, 0.7, 0.8], 6, "#7a4a30").move(0, 0, HIGH), leaf(5.2, 3.0, "#6fb04a", 0.5, 3, 0.5).turn("z", 0.6).move(-0.3, 0.2, HIGH + 8.4))
    # A cap with a crest from front to back.
    crest = cap(colors[5], 1.3, 0.55, 1.03).add(rim(dark[5], 0.9, 1.1))
    for at in range(5):
        angle = 0.55 + at * 0.5
        far, long = 6.2, (2.6, 3.8, 4.4, 3.8, 2.6)[at]
        fin = lathe([(2.0, 0), (1.7, long * 0.5), (0, long)], 5, "#f6c93c").size(1, 0.45, 1).turn("y", math.pi / 2 - angle).move(far * math.cos(angle), 0, far * 0.93 * math.sin(angle))
        crest.add(fin.move(0, 0, HIGH))
    # Two buns and a band.
    buns = cap(colors[6], 1.5, 0.5, 1.02)
    for side in (-1, 1):
        buns.add(ball(3.0, colors[6], 8, 5).move(-0.6, side * 5.1, HIGH + 6.0), lathe([(2.0, -0.5), (2.5, 0), (2.0, 0.5)], 8, CREAM).turn("x", -side * 0.75).move(-0.5, side * 3.7, HIGH + 4.5))
    buns.add(rim(CREAM, 1.2, 0.9, 6.7))
    # A paper crown.
    crown, sides = Solid(), 7
    low, high, tips = [], [], []
    for at in range(sides):
        a, b = TAU * at / sides, TAU * (at + 0.5) / sides
        low.append(((6.4 * math.cos(a), 6.4 * math.sin(a), 1.2), (6.4 * math.cos(b), 6.4 * math.sin(b), 1.2)))
        high.append((6.9 * math.cos(a), 6.9 * math.sin(a), 4.2))
        tips.append((7.5 * math.cos(b), 7.5 * math.sin(b), 8.2))
    for at in range(sides):
        after = (at + 1) % sides
        a, b, c, e, f = (crown.corner(*place) for place in (low[at][0], low[at][1], low[after][0], high[at], high[after]))
        tip = crown.corner(*tips[at])
        crown.quad(a, b, tip, e, colors[7])
        crown.quad(b, c, f, tip, colors[7], -3)
        crown.add(ball(0.95, GOLD, 6, 3).move(*tips[at]))
    crown.add(lathe([(6.3, 0.8), (6.95, 1.2), (6.95, 2.4), (6.5, 2.8)], 14, GOLD, closed=False))
    crown.add(cap("#e9b04a", 0.6, 0.2).move(0, 0, -HIGH))
    crown.move(0, 0, HIGH)
    return [hat.turn("y", BACK - 0.06) for hat in (bobble, cap_, straw, hood, acorn, crest, buns, crown)]


def snake_hat():
    """The mamba's head, worn over the hat: a hood, a long snout and eyes."""
    green, light = SHIRTS[8], SHIRTS[9]
    out = ball(9.2, green, 9, 5, 0.6).size(1.05, 1, 1).move(1.0, 0, HIGH + 4.6)
    out.add(ball(6.6, green, 8, 4, 0.52).size(1.35, 1, 1).move(8.2, 0, HIGH + 4.0))
    out.add(ball(6.2, "#f6dfa0", 8, 3, 0.36).size(1.32, 1, 1).move(8.0, 0, HIGH + 2.4))
    for side in (-1, 1):
        out.add(ball(2.5, "#ffd93c", 7, 4).move(6.6, side * 4.6, HIGH + 8.6), ball(1.25, INK, 6, 3, 1.5).move(8.6, side * 4.9, HIGH + 8.9))
        out.add(ball(0.7, INK, 4, 2).move(16.0, side * 1.9, HIGH + 5.6))
        out.add(lathe([(0.9, 0), (0, -3.2)], 5, "#fffaf0").move(13.6, side * 2.6, HIGH + 1.6))
    for at in range(3):
        out.add(ball(2.2, light, 6, 2, 0.4).move(-4.2 + at * 3.6, 0, HIGH + 9.6 - abs(at - 1.2) * 0.7))
    # The tongue.
    out.add(tube([(14.5, 0, HIGH + 2.2), (19.5, 0, HIGH + 1.6)], 0.6, 4, "#e2483d"))
    return out


def snake_joint():
    """What joins two of the caught: a round of its body."""
    green, light, belly = SHIRTS[8], SHIRTS[9], "#f6dfa0"
    color = lambda band, side: light if (side in (1, 2, 5, 6)) == (band % 2 == 0) else green
    return lathe([(2.6, -4.6), (4.6, -2.4), (5.2, 0), (4.6, 2.4), (2.6, 4.6)], 8, color).turn("y", math.pi / 2)


def snake_tail():
    green, light = SHIRTS[8], SHIRTS[9]
    return tube([(0, 0, 0), (-5, 0, -0.8), (-10, 1.2, -2.6), (-15, 0, -3.8), (-19, -1.6, -3.0)], [4.4, 3.8, 2.8, 1.7, 0.4], 7, [green, light, green, light])


def fans():
    """Those who watch: one piece each, with their arms up or down."""
    out = []
    tops = ["#e5574a", "#f3c13a", "#4c8fe0", "#54b872", "#a56adf", "#f08a44"]
    hair = ["#4a2f2a", "#2c2634", "#b06a34", "#6a3f2c", "#e0b45a", "#35304a"]
    for at in range(6):
        skin = SKINS[(at * 3 + 1) % 4]
        one = lathe([(3.4, 0), (4.4, 0.6), (4.6, 4.0), (3.4, 9.0), (1.6, 10.6)], 6, [NAVY, NAVY, tops[at], tops[at]])
        one.add(ball(4.3, skin, 7, 4).move(0, 0, 13.6))
        one.add(lathe([(4.7, 0.6), (4.4, 2.6), (0, 5.0)], 7, hair[at] if at % 3 else tops[(at + 2) % 6]).move(-0.5, 0, 13.4))
        for side in (-1, 1):
            one.add(ball(0.85, INK, 4, 2, 1.5).size(0.5, 1, 1).move(3.95, side * 1.5, 13.4))
            up = at % 2 == 0
            hand = (1.0, side * 6.2, 15.2) if up else (2.4, side * 5.2, 5.4)
            one.add(tube([(0, side * 3.2, 8.6), hand], [1.3, 1.1], 4, tops[at]), ball(1.5, CREAM, 4, 2).move(*hand))
        out.append(one)
    return out


def props():
    """What the players hold and what flies."""
    out = {}
    ring = lathe([(8.0, 0), (10.6, 0), (10.2, 1.1), (8.4, 1.1), (8.0, 0)], 20, "#fff3cf", closed=False)
    for at, (a, b, c, color, lift, shine) in enumerate(ring.faces):
        ring.faces[at] = (a, b, c, color if (at // 2 % 20) % 5 else "#ffffff", lift, True)
    out["ring"] = ring
    out["wake"] = lathe([(11.0, 0), (10.7, 0.5), (9.7, 0.5)], 14, "#e4f6fc", closed=False)
    out["puff"] = ball(1.0, "#fbf6ea", 5, 3).rough(5, 0.12)
    out["dust"] = ball(1.0, "#d9b384", 5, 3).rough(6, 0.12)
    out["drop"] = ball(1.0, "#dff3fb", 5, 3, 1.3)
    out["spark"] = ball(1.0, "#ffd25a", 4, 2, 1.4)
    out["star"] = star()
    for at, color in enumerate(["#ff5a4e", "#ffd23c", "#58d07a", "#ff8fd0", "#5ab4ff"]):
        out[f"bit_{at}"] = slab([(-1.6, -0.9), (1.6, -0.9), (1.6, 0.9), (-1.6, 0.9)], 0.35, color)
    return out


def star():
    points = [(r * math.cos(TAU * at / 10), r * math.sin(TAU * at / 10)) for at, r in enumerate([2.6, 1.2] * 5)]
    out = Solid()
    top, low = out.corner(0, 0, 0.8), out.corner(0, 0, -0.8)
    rim = [out.corner(x, y, 0) for x, y in points]
    for at in range(10):
        after = (at + 1) % 10
        out.face(rim[at], rim[after], top, "#ffdc4a", 0, True)
        out.face(rim[at], rim[after], low, "#ffdc4a", 0, True)
    return out


def solids():
    out = {}
    for at, shirt in enumerate(SHIRTS):
        out[f"body_{at}"], out[f"arm_{at}"] = body(shirt), arm(shirt)
    for at, skin in enumerate(SKINS):
        out[f"head_{at}"] = head(skin)
    for at, hat in enumerate(hats()):
        out[f"hat_{at}"] = hat
    out["peg"], out["boot"] = peg(), boot()
    out["snake_hat"], out["snake_joint"], out["snake_tail"] = snake_hat(), snake_joint(), snake_tail()
    for at, fan in enumerate(fans()):
        out[f"fan_{at}"] = fan
    out.update(props())
    return out
