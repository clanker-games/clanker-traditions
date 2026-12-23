"""The pick screen: a green hill, and a stage for the players to stand on."""
from kit import *
from nature import bunting

GREENS = alike("#5b9647", "#538d42", "#66a04c")


def hill():
    color = lambda x, y: GREENS[int(abs(math.sin(x * 0.02 + y * 0.03) + math.sin(x * 0.007)) * 1.7) % 3]
    rise = lambda x, y: -4 if y > -20 else -4 + (y + 20) * 0.0 + 14 * math.sin(x * 0.008 + 1) * min(-(y + 20) / 200, 1)
    return ground(-520, 520, -520, 110, 42, rise, color, 5)


def stage():
    out, dice = Solid(), Dice(2)
    tones = alike("#b98a56", "#b0814e", "#c2945f")
    for at in range(17):
        out.add(box(15.4, 52, 5, tones[at % 3], 0.5).move((at - 8) * 15.8, 34, -2.5))
    out.add(box(270, 3, 9, "#cf4038", 0.8).move(0, 60.5, -4.4))
    for at in range(17):
        out.add(lathe([(0, 0), (2.0, 0.6), (0, 1.2)], 6, "#f0b92e").turn("x", -math.pi / 2).move((at - 8) * 15.8, 61.8, -4.4))
    return out


def solids():
    return {
        "hill": hill().pieces(300),
        "stage": stage().pieces(140),
        "garland": bunting(140, 15, ["#cf4038", "#f0b92e", "#3a76dc", "#5b9647", "#ec70a8", "#e4d6b8"], many=14, tall=9, wide=7.4),
    }
