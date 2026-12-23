#!/usr/bin/env python3
"""Writes the meshes in assets/: the log, the pine, the rock
and the ring under your own feet.

Run from the repository's root: python3 art/make_assets.py
The log's radius and length are LOG_RADIUS and LOG_LENGTH of src/logrolling.rs,
and a test holds the two together.
"""
import math

RADIUS, LENGTH, SIDES, RINGS = 36.0, 200.0, 20, 6


def solid(name, corners, triangles):
    lines = [f"solid {name}"]
    lines += [f"corner {key} {x:.2f} {y:.2f} {z:.2f}" for key, (x, y, z) in corners.items()]
    lines += [f"triangle {a} {b} {c} {key}" for a, b, c, key in triangles]
    return "\n".join(lines) + "\n"


def log():
    """Along the upright axis, so it is the physics' cylinder; the game lays it down."""
    corners, triangles = {}, []
    at = lambda ring, side: f"r{ring}s{side % SIDES}"
    for ring in range(RINGS + 1):
        for side in range(SIDES):
            angle = 2 * math.pi * side / SIDES
            corners[at(ring, side)] = (RADIUS * math.cos(angle), RADIUS * math.sin(angle), LENGTH * (ring / RINGS - 0.5))
    for ring in range(RINGS):
        for side in range(SIDES):
            # Three stripes with the bark off show how it turns; the rest is
            # bark in patches of three browns.
            if side in (0, 6, 7, 13):
                key = "w" if (ring + side) % 5 else "v"
            else:
                key = "bcdc"[(side * 3 + ring * 5 + (side * ring) % 3) % 4]
            a, b, c, e = at(ring, side), at(ring, side + 1), at(ring + 1, side + 1), at(ring + 1, side)
            triangles += [(a, b, c, key), (a, c, e, key)]
    # The sawn ends: a rim of bark, a pale ring, and a darker heart.
    for end, ring in (("n", 0), ("p", RINGS)):
        z = LENGTH * (ring / RINGS - 0.5)
        corners[f"{end}m"] = (0.0, 0.0, z)
        for side in range(SIDES):
            angle = 2 * math.pi * side / SIDES
            for band, share in (("o", 0.88), ("i", 0.4)):
                corners[f"{end}{band}{side}"] = (share * RADIUS * math.cos(angle), share * RADIUS * math.sin(angle), z)
        for side in range(SIDES):
            after = (side + 1) % SIDES
            outer, inner = f"{end}o", f"{end}i"
            triangles += [(at(ring, side), at(ring, after), f"{outer}{after}", "b"), (at(ring, side), f"{outer}{after}", f"{outer}{side}", "b")]
            triangles += [(f"{outer}{side}", f"{outer}{after}", f"{inner}{after}", "x"), (f"{outer}{side}", f"{inner}{after}", f"{inner}{side}", "x")]
            triangles.append((f"{inner}{side}", f"{inner}{after}", f"{end}m", "w"))
    return solid("log", corners, triangles)


def cone(corners, triangles, tag, sides, radius, low, high, key, lift=0.0):
    corners[f"{tag}t"] = (0.0, 0.0, high)
    corners[f"{tag}b"] = (0.0, 0.0, low + lift)
    for side in range(sides):
        angle = 2 * math.pi * side / sides + 0.3 * lift
        corners[f"{tag}{side}"] = (radius * math.cos(angle), radius * math.sin(angle), low)
    for side in range(sides):
        after = (side + 1) % sides
        triangles += [(f"{tag}{side}", f"{tag}{after}", f"{tag}t", key), (f"{tag}{side}", f"{tag}{after}", f"{tag}b", key)]


def pine():
    corners, triangles = {}, []
    cone(corners, triangles, "k", 5, 4.0, 0.0, 30.0, "b")
    cone(corners, triangles, "a", 7, 20.0, 12.0, 46.0, "h", 3.0)
    cone(corners, triangles, "c", 7, 15.0, 30.0, 62.0, "h", 2.0)
    cone(corners, triangles, "e", 7, 10.0, 48.0, 78.0, "i", 1.0)
    return solid("pine", corners, triangles)


def rock():
    corners, triangles = {}, []
    cone(corners, triangles, "r", 6, 12.0, 0.0, 9.0, "s", 1.0)
    return solid("rock", corners, triangles)


def ring():
    """The mark under your own feet: a flat band with a little thickness."""
    corners, triangles, sides = {}, [], 16
    for side in range(sides):
        angle = 2 * math.pi * side / sides
        for name, radius, z in (("a", 9.5, 0.0), ("b", 9.5, 0.8), ("c", 7.0, 0.8), ("e", 7.0, 0.0)):
            corners[f"{name}{side}"] = (radius * math.cos(angle), radius * math.sin(angle), z)
    for side in range(sides):
        after = (side + 1) % sides
        for one, two in ("ab", "bc", "ce", "ea"):
            triangles += [(f"{one}{side}", f"{one}{after}", f"{two}{after}", "y"), (f"{one}{side}", f"{two}{after}", f"{two}{side}", "y")]
    return solid("ring", corners, triangles)


if __name__ == "__main__":
    with open("assets/river.mesh", "w", newline="\n") as file:
        file.write("# Written by art/make_assets.py: change that, not this.\n\n")
        file.write("\n".join([log(), pine(), rock(), ring()]))
