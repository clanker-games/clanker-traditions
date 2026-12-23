"""Shapes for the meshes: turned wood, planks, leaves and stones, in a few
colors. Everything is plain Python, and the same every time it runs.

A color is written as `#rrggbb`, the shade a face has when the light falls
along it. The engine holds 32 colors, in ramps from shade to light, and turns
the hue and lifts the lightness of a triangle on top of that (`nudge`): `paint`
finds the ramp and the nudge that come nearest.
"""
import math
from functools import lru_cache

# Each from shade to light. A shade leans to blue and purple, a light to yellow.
RAMPS = {
    "red": [("a", "#8a1c38"), ("b", "#dc3c3a"), ("c", "#f56a4c")],
    "orange": [("d", "#a43f24"), ("e", "#ee8230"), ("f", "#ffac48")],
    "yellow": [("g", "#b36c20"), ("h", "#f0b92e"), ("i", "#ffdc5c")],
    "green": [("j", "#285640"), ("k", "#5b9647"), ("l", "#94c45a")],
    "teal": [("m", "#145a70"), ("n", "#23a39f"), ("o", "#5ad2ba")],
    "blue": [("p", "#233788"), ("q", "#3a76dc"), ("r", "#66a9f6")],
    "purple": [("s", "#472884"), ("t", "#8850d0"), ("u", "#b27eea")],
    "pink": [("v", "#a03a7c"), ("w", "#ec70a8"), ("x", "#ffa6c4")],
    "wood": [("y", "#4a2c32"), ("z", "#946240"), ("1", "#c99a62"), ("2", "#f2dcae")],
    "stone": [("3", "#383d5c"), ("4", "#7f869e"), ("5", "#bdc4d0"), ("6", "#eff1f5")],
}
TAU = 2 * math.pi
MOST_CORNERS, MOST_TRIANGLES = 256, 512


def rgb(color):
    return tuple(int(color[at:at + 2], 16) for at in (1, 3, 5))


def hsl(color):
    r, g, b = (part / 255 for part in color)
    most, least = max(r, g, b), min(r, g, b)
    light, chroma = (most + least) / 2, most - least
    if chroma == 0:
        return 0.0, 0.0, light
    if most == r:
        hue = ((g - b) / chroma) % 6
    elif most == g:
        hue = (b - r) / chroma + 2
    else:
        hue = (r - g) / chroma + 4
    return hue * 60, chroma / (1 - abs(2 * light - 1)), light


def unhsl(hue, saturation, light):
    light = min(max(light, 0), 1)
    chroma = (1 - abs(2 * light - 1)) * min(saturation, 1)
    part = (hue % 360) / 60
    x = chroma * (1 - abs(part % 2 - 1))
    r, g, b = [(chroma, x, 0), (x, chroma, 0), (0, chroma, x), (0, x, chroma), (x, 0, chroma), (chroma, 0, x)][int(part) % 6]
    low = light - chroma / 2
    return tuple(round((v + low) * 255) for v in (r, g, b))


def mix(a, b, share):
    """The color `share` of the way from `a` to `b`."""
    parts = (round(x + (y - x) * share) for x, y in zip(rgb(a), rgb(b)))
    return "#%02x%02x%02x" % tuple(parts)


def around(color):
    """The shade and the light that go with `color`: what its ramp should have."""
    hue, saturation, light = hsl(rgb(color))
    shade = mix(color, "#2c2a5c", 0.52)
    return rgb(shade), unhsl(hue + (3 if hue < 60 else -5), saturation, light + (1 - light) * 0.25)


@lru_cache(maxsize=None)
def paint(color):
    """The key and the nudge nearest to `color`, in shade and light too."""
    if color in ALIKE and ALIKE[color] != color:
        # The same key as the first of its kind, so that they stay a family.
        key, turn, lift = paint(ALIKE[color])
        (h0, _, l0), (h1, _, l1) = hsl(rgb(ALIKE[color])), hsl(rgb(color))
        return key, max(-180, min(180, turn + round((h1 - h0 + 180) % 360 - 180))), lift + round((l1 - l0) * 100)
    want, (shade, lit) = rgb(color), around(color)
    hue, saturation, light = hsl(want)
    best = None
    for ramp in RAMPS.values():
        for at in range(1, len(ramp) - 1):
            key, name = ramp[at]
            own_hue, own_saturation, own_light = hsl(rgb(name))
            turn = round((hue - own_hue + 180) % 360 - 180)
            for turn in {0, turn}:
                lift = round((light - own_light) * 100)
                off = ((turn / 6) ** 2 * 20 + max(abs(turn) - 25, 0) ** 2 * 6) * saturation + (lift / 3) ** 2 + 20000 * (saturation - own_saturation) ** 2
                for near, goal, weight in ((at, want, 1.0), (at - 1, shade, 0.2), (at + 1, lit, 0.2)):
                    h, s, l = hsl(rgb(ramp[near][1]))
                    got = unhsl(h + turn, s, l + lift / 100)
                    off += weight * sum((a - b) ** 2 for a, b in zip(got, goal))
                if best is None or off < best[0]:
                    best = (off, key, turn, lift)
    return best[1:]


ALIKE = {}


def alike(*colors):
    """A few tones of one thing, that take their shade and light from the
    first's ramp."""
    for color in colors:
        ALIKE[color] = colors[0]
    return list(colors)


def palette():
    lines = [
        "# Written by art/make_assets.py: change RAMPS in art/kit.py, not this.",
        "# KEY NAME #rrggbb, and each material a ramp from shade to light. The",
        "# meshes turn a triangle's hue and lift its lightness on top of these.",
    ]
    for name, ramp in RAMPS.items():
        lines += [f"{key} {name}_{at} {color}" for at, (key, color) in enumerate(ramp)]
    lines += [f"ramp {name} {' '.join(key for key, _ in ramp)}" for name, ramp in RAMPS.items()]
    return "\n".join(lines) + "\n"


class Dice:
    """Numbers that look like chance and are the same every time."""

    def __init__(self, seed):
        self.state = (seed * 2654435761 + 97) % 2**32

    def unit(self):
        self.state = (self.state * 1664525 + 1013904223) % 2**32
        return (self.state >> 8) / 2**24

    def between(self, low, high):
        return low + (high - low) * self.unit()

    def pick(self, among):
        return among[int(self.unit() * len(among)) % len(among)]


class Solid:
    """Corners and triangles, each triangle with its color and a lift of its
    lightness, and whether it gives light."""

    def __init__(self):
        self.corners, self.faces = [], []

    def corner(self, x, y, z):
        self.corners.append((x, y, z))
        return len(self.corners) - 1

    def face(self, a, b, c, color, lift=0, shine=False):
        self.faces.append((a, b, c, color, lift, shine))

    def quad(self, a, b, c, e, color, lift=0, shine=False):
        self.face(a, b, c, color, lift, shine)
        self.face(a, c, e, color, lift, shine)

    def add(self, *others):
        for other in others:
            base = len(self.corners)
            self.corners += other.corners
            self.faces += [(a + base, b + base, c + base, *rest) for a, b, c, *rest in other.faces]
        return self

    def map(self, change):
        self.corners = [change(*corner) for corner in self.corners]
        return self

    def move(self, x=0.0, y=0.0, z=0.0):
        return self.map(lambda a, b, c: (a + x, b + y, c + z))

    def size(self, x, y=None, z=None):
        y, z = x if y is None else y, x if z is None else z
        return self.map(lambda a, b, c: (a * x, b * y, c * z))

    def turn(self, axis, angle):
        """About the x, y or z axis, by the right-hand rule."""
        s, k = math.sin(angle), math.cos(angle)
        return self.map({
            "x": lambda x, y, z: (x, y * k - z * s, y * s + z * k),
            "y": lambda x, y, z: (x * k + z * s, y, z * k - x * s),
            "z": lambda x, y, z: (x * k - y * s, x * s + y * k, z),
        }[axis])

    def rough(self, seed, by):
        """Every corner a little off, corners at one place together."""
        dice, off = Dice(seed), {}

        def change(x, y, z):
            at = (round(x, 2), round(y, 2), round(z, 2))
            if at not in off:
                off[at] = tuple(dice.between(-by, by) for _ in range(3))
            dx, dy, dz = off[at]
            return x + dx, y + dy, z + dz

        return self.map(change)

    def dappled(self, seed, by):
        """Every triangle a little lighter or darker than its color."""
        dice = Dice(seed)
        self.faces = [(a, b, c, color, lift + round(dice.between(-by, by)), shine) for a, b, c, color, lift, shine in self.faces]
        return self

    def copy(self):
        other = Solid()
        other.corners, other.faces = list(self.corners), list(self.faces)
        return other

    def text(self, name):
        """The `solid` lines, corners at one place written once."""
        places, lines, used, written = {}, [], {}, []
        for a, b, c, color, lift, shine in self.faces:
            keys = []
            for at in (a, b, c):
                place = tuple(round(v, 2) + 0.0 for v in self.corners[at])
                keys.append(places.setdefault(place, len(places)))
            if len(set(keys)) < 3 or flat(*(self.corners[at] for at in (a, b, c))):
                continue
            for key in keys:
                used[key] = True
            key, hue, light = paint(color)
            light = min(max(light + lift, -100), 100)
            nudge = f" nudge {hue} {light}" if hue or light else ""
            written.append(f"triangle {' '.join('c%d' % at for at in keys)} {key}{nudge}{' shine' if shine else ''}")
        for place, at in places.items():
            if at in used:
                lines.append("corner c%d %g %g %g" % (at, *place))
        assert len(lines) <= MOST_CORNERS and len(written) <= MOST_TRIANGLES, f"{name}: {len(lines)} corners, {len(written)} triangles"
        return "\n".join([f"solid {name}", *lines, *written]) + "\n"

    def pieces(self, across):
        """The solid cut into pieces the engine takes, by where its triangles
        are: `across` units wide at first, and each halved until it fits."""
        cells = {}
        for face in self.faces:
            x = sum(self.corners[at][0] for at in face[:3]) / 3
            y = sum(self.corners[at][1] for at in face[:3]) / 3
            cells.setdefault((math.floor(x / across), math.floor(y / across)), []).append(face)
        out = []
        for _, faces in sorted(cells.items()):
            out += self.fitting(faces, 0)
        return out

    def fitting(self, faces, axis):
        places = {tuple(round(v, 2) for v in self.corners[at]) for face in faces for at in face[:3]}
        if len(faces) <= MOST_TRIANGLES and len(places) <= MOST_CORNERS:
            piece = Solid()
            piece.corners, piece.faces = self.corners, faces
            return [piece]
        middle = lambda face: sum(self.corners[at][axis] for at in face[:3])
        faces = sorted(faces, key=middle)
        half = len(faces) // 2
        return self.fitting(faces[:half], 1 - axis) + self.fitting(faces[half:], 1 - axis)


def flat(a, b, c):
    """Whether the triangle has no area to speak of."""
    u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
    cross = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
    return math.sqrt(sum(part * part for part in cross)) < 0.004


def together(*solids):
    return Solid().add(*solids)


def lathe(rings, sides, colors, turned=0.0, squash=1.0, closed=True):
    """Turned on a lathe: `rings` are (radius, height) from the bottom, and
    `colors` one a band between two of them, or a function of (band, side).
    A radius of 0 is a point. `squash` is its depth as a share of its width."""
    out = Solid()
    color_of = colors if callable(colors) else (lambda band, side: colors[band] if isinstance(colors, (list, tuple)) else colors)
    rows = []
    for radius, height in rings:
        if radius <= 0:
            rows.append([out.corner(0, 0, height)] * sides)
            continue
        row = []
        for side in range(sides):
            angle = TAU * side / sides + turned
            row.append(out.corner(radius * math.cos(angle), radius * math.sin(angle) * squash, height))
        rows.append(row)
    for band in range(len(rows) - 1):
        low, high = rows[band], rows[band + 1]
        for side in range(sides):
            after = (side + 1) % sides
            color = color_of(band, side)
            if low[side] != low[after]:
                out.face(low[side], low[after], high[after], color)
            if high[side] != high[after]:
                out.face(low[side], high[after], high[side], color)
    if closed:
        for row, (radius, height), band in ((rows[0], rings[0], 0), (rows[-1], rings[-1], len(rows) - 2)):
            if radius > 0:
                middle = out.corner(0, 0, height)
                for side in range(sides):
                    out.face(row[side], row[(side + 1) % sides], middle, color_of(band, side))
    return out


def ball(radius, color, sides=8, rows=5, tall=1.0, squash=1.0, turned=0.0):
    rings = [(radius * math.sin(math.pi * at / rows), -radius * tall * math.cos(math.pi * at / rows)) for at in range(rows + 1)]
    rings[0], rings[-1] = (0, rings[0][1]), (0, rings[-1][1])
    return lathe(rings, sides, color, turned, squash)


def box(x, y, z, color, edge=0.0, top=None):
    """Of this size about its middle, its edges cut by `edge`. `top` is the
    color of the face on top."""
    out = Solid()
    x, y, z, top = x / 2, y / 2, z / 2, top or color
    if edge <= 0:
        at = [out.corner(sx * x, sy * y, sz * z) for sz in (-1, 1) for sy in (-1, 1) for sx in (-1, 1)]
        for a, b, c, e, shade in ((0, 1, 3, 2, color), (4, 5, 7, 6, top), (0, 1, 5, 4, color), (2, 3, 7, 6, color), (0, 2, 6, 4, color), (1, 3, 7, 5, color)):
            out.quad(at[a], at[b], at[c], at[e], shade)
        return out
    # Three small faces' corners at each corner of the box.
    at = {}
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                at[sx, sy, sz] = (
                    out.corner(sx * x, sy * (y - edge), sz * (z - edge)),
                    out.corner(sx * (x - edge), sy * y, sz * (z - edge)),
                    out.corner(sx * (x - edge), sy * (y - edge), sz * z),
                )
                out.face(*at[sx, sy, sz], top if sz > 0 else color)
    ring = ((-1, -1), (1, -1), (1, 1), (-1, 1))
    for s in (-1, 1):
        out.quad(*(at[s, p, q][0] for p, q in ring), color)
        out.quad(*(at[p, s, q][1] for p, q in ring), color)
        out.quad(*(at[p, q, s][2] for p, q in ring), top if s > 0 else color)
        for t in (-1, 1):
            shade = top if t > 0 else color
            out.quad(at[-1, s, t][1], at[1, s, t][1], at[1, s, t][2], at[-1, s, t][2], shade)
            out.quad(at[s, -1, t][0], at[s, 1, t][0], at[s, 1, t][2], at[s, -1, t][2], shade)
            out.quad(at[s, t, -1][0], at[s, t, 1][0], at[s, t, 1][1], at[s, t, -1][1], color)
    return out


def tube(path, radii, sides, color, squash=1.0, closed=True):
    """Round about a path of (x, y, z) places. `color` is one, or one a piece."""
    out, rows = Solid(), []
    radii = radii if isinstance(radii, (list, tuple)) else [radii] * len(path)
    for at, (place, radius) in enumerate(zip(path, radii)):
        before, after = path[max(at - 1, 0)], path[min(at + 1, len(path) - 1)]
        way = unit([q - p for p, q in zip(before, after)])
        side = cross(way, (0, 0, 1)) if abs(way[2]) < 0.95 else cross(way, (0, 1, 0))
        side = unit(side)
        up = cross(side, way)
        row = []
        for one in range(sides):
            s, k = math.sin(TAU * one / sides), math.cos(TAU * one / sides)
            row.append(out.corner(*(p + radius * (k * a + s * squash * b) for p, a, b in zip(place, side, up))))
        rows.append(row)
    shades = color if isinstance(color, (list, tuple)) else [color] * (len(path) - 1)
    for piece, shade in enumerate(shades):
        for one in range(sides):
            after = (one + 1) % sides
            out.quad(rows[piece][one], rows[piece][after], rows[piece + 1][after], rows[piece + 1][one], shade)
    if closed:
        for row, place, shade in ((rows[0], path[0], shades[0]), (rows[-1], path[-1], shades[-1])):
            middle = out.corner(*place)
            for one in range(sides):
                out.face(row[one], row[(one + 1) % sides], middle, shade)
    return out


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(v):
    long = math.sqrt(sum(part * part for part in v)) or 1.0
    return tuple(part / long for part in v)


def slab(outline, thick, color, side=None):
    """A flat shape, `outline` its (x, y) corners in order round a shape with
    no hollows, lying on the ground and `thick` high."""
    out, side = Solid(), side or color
    low = [out.corner(x, y, 0) for x, y in outline]
    high = [out.corner(x, y, thick) for x, y in outline]
    middle = [sum(p[axis] for p in outline) / len(outline) for axis in (0, 1)]
    top, bottom = out.corner(*middle, thick), out.corner(*middle, 0)
    for at in range(len(outline)):
        after = (at + 1) % len(outline)
        out.face(high[at], high[after], top, color)
        out.face(low[at], low[after], bottom, side)
        out.quad(low[at], low[after], high[after], high[at], side)
    return out


def blot(radius, thick, color, seed, sides=9, wobble=0.25, deep=1.0, side=None):
    """An uneven patch, lying on the ground. With no thickness it is its top
    alone, a little over the ground."""
    dice = Dice(seed)
    outline = []
    for at in range(sides):
        far = radius * dice.between(1 - wobble, 1 + wobble)
        outline.append((far * math.cos(TAU * at / sides), far * deep * math.sin(TAU * at / sides)))
    if thick > 0:
        return slab(outline, thick, color, side)
    out = Solid()
    rim, middle = [out.corner(x, y, 0.2) for x, y in outline], out.corner(0, 0, 0.2)
    for at in range(sides):
        out.face(rim[at], rim[(at + 1) % sides], middle, color)
    return out


def leaf(long, wide, color, bend=0.6, pieces=3, rise=0.0, under=None):
    """A leaf that lies along +x and bends down, folded along its rib."""
    out = Solid()
    rib, left, right = [], [], []
    for at in range(pieces + 1):
        share = at / pieces
        x = long * share * (1 - 0.18 * share * bend)
        z = rise * share * long - bend * long * 0.5 * share * share
        half = wide * 0.5 * math.sin(math.pi * min(share * 0.86 + 0.1, 1.0)) if at < pieces else 0.0
        rib.append(out.corner(x, 0, z))
        left.append(out.corner(x, -half, z - half * 0.35))
        right.append(out.corner(x, half, z - half * 0.35))
    for at in range(pieces):
        out.quad(rib[at], rib[at + 1], left[at + 1], left[at], color)
        out.quad(rib[at], rib[at + 1], right[at + 1], right[at], under or color, 0 if under else -4)
    return out


def ground(x0, x1, y0, y1, step, height, color, seed=1, wander=0.32, lift=3):
    """Land from (x0, y0) to (x1, y1) in cells of about `step`, with corners
    that wander, `height` and `color` functions of (x, y)."""
    out, dice = Solid(), Dice(seed)
    across, deep = max(round((x1 - x0) / step), 1), max(round((y1 - y0) / step), 1)
    rows = []
    for row in range(deep + 1):
        line = []
        for spot in range(across + 1):
            x, y = x0 + (x1 - x0) * spot / across, y0 + (y1 - y0) * row / deep
            if 0 < spot < across:
                x += dice.between(-wander, wander) * step
            if 0 < row < deep:
                y += dice.between(-wander, wander) * step
            line.append(out.corner(x, y, height(x, y)))
        rows.append(line)
    for row in range(deep):
        for spot in range(across):
            a, b, c, e = rows[row][spot], rows[row][spot + 1], rows[row + 1][spot + 1], rows[row + 1][spot]
            halves = ((a, b, c), (a, c, e)) if (row + spot) % 2 else ((a, b, e), (b, c, e))
            for half in halves:
                x = sum(out.corners[at][0] for at in half) / 3
                y = sum(out.corners[at][1] for at in half) / 3
                shade = color(x, y) if callable(color) else color
                out.face(*half, shade, round(dice.between(-lift, lift)))
    return out


def gable(x, y, z, color, end=None, over=0.0):
    """A roof over a house `x` wide and `y` deep, its ridge along x and `z`
    high, `over` the walls by so much. It stands on z = 0."""
    out, end = Solid(), end or color
    px, py = x / 2 + over, y / 2 + over
    drop = -z * over / (y / 2)
    a, b, c, e = (out.corner(sx * px, sy * py, drop) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)))
    left, right = out.corner(-px, 0, z), out.corner(px, 0, z)
    out.quad(a, b, right, left, color)
    out.quad(e, c, right, left, color)
    out.face(a, e, left, end)
    out.face(b, c, right, end)
    out.quad(a, b, c, e, end)
    return out


def hip(x, y, z, color, over=0.0, ridge=0.3):
    """A roof that slopes to all four sides, with a ridge along x."""
    out = Solid()
    px, py, half = x / 2 + over, y / 2 + over, x * ridge / 2
    a, b, c, e = (out.corner(sx * px, sy * py, 0) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)))
    left, right = out.corner(-half, 0, z), out.corner(half, 0, z)
    out.quad(a, b, right, left, color)
    out.quad(e, c, right, left, color)
    out.face(a, e, left, color, -2)
    out.face(b, c, right, color, -2)
    out.quad(a, b, c, e, color, -8)
    return out


def stone(radius, color, seed, tall=0.7, sides=7):
    rings = [(radius * 0.86, 0), (radius, radius * tall * 0.4), (radius * 0.62, radius * tall * 0.9), (0, radius * tall)]
    return lathe(rings, sides, color, closed=False).rough(seed, radius * 0.14).dappled(seed, 4)
