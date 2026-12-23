"""Burning ball: a street of adobe houses in Michoacan at night, with paper
flags across it. Only the ball lights it, and a few lamps. The game is the
Purepecha people's: no sun and no other sign of theirs is drawn.
"""
from kit import *

LIME = "#d9cbb0"
BANDS = ["#a03a34", "#3a6f8c", "#a03a34", "#c07a34"]
TILE = alike("#a8573c", "#9c4e36", "#b26143")


def casa(at):
    """A house 30 wide and 44 deep, of `at`'s height, in white with a painted
    foot, a roof of tiles, and a door or a window with a lamp behind it."""
    tall = (46, 40, 52, 43)[at]
    out = box(29.4, 44, tall, LIME).move(0, 0, tall / 2).add(box(30, 44.6, 13, BANDS[at]).move(0, 0, 6))
    out.add(gable(29.6, 44, 15, TILE[at % 3], LIME, 4).move(0, 0, tall))
    for x in range(5):
        out.add(tube([(-12 + x * 6, 27, tall - 2.2), (-12 + x * 6, 1, tall + 15.2)], 1.3, 4, TILE[(x + at) % 3], closed=False))
    if at % 2 == 0:
        out.add(box(11, 2, 23, "#5a3a34", 0.6).move(-5, 22, 11), box(8.4, 2.6, 20, "#7a4a34").move(-5, 22, 10.5))
        out.add(box(9, 2, 11, "#5a3a34", 0.5).move(8, 22, 27))
        glass = box(6.4, 2.6, 8.4, "#ffc04a").move(8, 22, 27)
    else:
        out.add(box(13, 2, 15, "#5a3a34", 0.6).move(0, 22, 25))
        glass = box(10, 2.6, 12, "#ffb73c").move(0, 22, 25)
        out.add(box(15, 6, 2.4, "#7a4a34").move(0, 24, 17))
        for x in (-4, 0, 4):
            out.add(ball(2.0, ("#cf4a5a", "#e8a03a", "#c85a8a")[x // 4], 5, 3).move(x, 25, 20))
    glass.faces = [(a, b, c, color, lift, True) for a, b, c, color, lift, _ in glass.faces]
    out.add(glass)
    if at % 2 == 1:
        out.add(box(1, 3.2, 12, "#5a3a34").move(0, 22, 25))
    return out


def paper():
    """A string of cut paper across the street, 60 long."""
    colors = ["#e2489a", "#f0b92e", "#35b8a8", "#ee6a3a", "#8850d0", "#5ab04a"]
    out = Solid()
    drop = lambda share: -4.0 * share * (1 - share) * 6
    out.add(tube([(60 * at / 6, 0, drop(at / 6)) for at in range(7)], 0.35, 3, LIME, closed=False))
    for at in range(6):
        x = 5 + at * 10
        z = drop(x / 60)
        top = [out.corner(x - 4.4, 0, z), out.corner(x + 4.4, 0, z)]
        low = [out.corner(x - 4.4, 0.6, z - 7), out.corner(x + 4.4, 0.6, z - 7)]
        out.quad(top[0], top[1], low[1], low[0], colors[at])
        for tooth in range(4):
            a, b, c = out.corner(x - 4.4 + tooth * 2.2, 0.6, z - 7), out.corner(x - 2.2 + tooth * 2.2, 0.6, z - 7), out.corner(x - 3.3 + tooth * 2.2, 0.7, z - 9.4)
            out.face(a, b, c, colors[at])
    return out


def lamp():
    """A clay lamp with a flame in it."""
    out = lathe([(3.4, 0), (4.6, 3), (4.2, 7), (3.0, 8)], 8, ["#a8573c", "#b5653f", "#a8573c"], closed=False)
    fire = lathe([(1.2, 6), (2.2, 9), (1.2, 12.5), (0, 16)], 6, ["#ff8a2e", "#ffc23c", "#ffe27a"])
    fire.faces = [(a, b, c, color, lift, True) for a, b, c, color, lift, _ in fire.faces]
    return out.add(fire)


def glows(solid):
    solid.faces = [(a, b, c, color, lift, True) for a, b, c, color, lift, _ in solid.faces]
    return solid


def pot(seed, color):
    return lathe([(4, 0), (6.4, 4), (6.6, 8), (4.0, 12), (4.6, 14)], 9, [color, mix(color, "#efe4cb", 0.5), color, color]).rough(seed, 0.2)


def solids():
    out = {f"casa_{at}": casa(at) for at in range(4)}
    out["paper"], out["lamp"] = paper(), lamp()
    out["pot_a"], out["pot_b"] = pot(1, "#a8573c"), pot(2, "#3a6f8c")
    # The ball: a bright heart in burning cloth, and the flames off it.
    out["ember"] = glows(ball(5.2, "#ffe9a0", 7, 5).rough(3, 0.5))
    cloth = ball(5.7, "#ff9a24", 7, 5).rough(8, 1.1)
    cloth.faces = [face for at, face in enumerate(cloth.faces) if at % 5 != 0]
    out["cloth"] = glows(cloth)
    for at, colors in enumerate([["#fff0b0", "#ffe27a", "#ffc23c", "#ff9e2c"], ["#ffc23c", "#ff9e2c", "#ff8420", "#f2601e"], ["#ff8a26", "#ff6a1e", "#ee4f1c", "#d23c1c"]]):
        out[f"flame_{at}"] = glows(lathe([(0, -0.7), (0.8, -0.2), (0.9, 0.3), (0.45, 1.1), (0, 2.1)], 5, colors))
    out["stick"] = tube([(0, 0, 0), (9, 0, 0), (16, 0, 0), (19, 1.6, 0), (20.5, 4.6, 0)], [1.0, 1.1, 1.3, 1.6, 1.3], 6, ["#c9925a", "#d8a468", "#d8a468", "#c9925a"])
    return out
