#!/usr/bin/env python3
"""Writes the colors and the meshes in assets/, and src/scenery.rs, the names
of the pieces of what is too large for one mesh.

Run from the repository's root: python3 art/make_assets.py
Then bake the light that stands still: cargo run --release --example bake

`art/kit.py` has the shapes and the colors, `art/people.py` the players, and
each round a file of its own. docs/art.md says what the game should look like.
"""
import importlib

import kit

FILES = ["people", "logrolling", "haka_pei", "canal_poles", "mamba", "clog_race", "bo_taoshi", "burning_ball", "barrel", "menu"]


def main():
    write("assets/palette.txt", kit.palette())
    scenery = []
    for name in FILES:
        solids, many, text = {}, 0, "# Written by art/make_assets.py: change that, not this.\n\n"
        for key, solid in importlib.import_module(name).solids().items():
            if isinstance(solid, list):
                names = [f"{key}_{at}" for at in range(len(solid))]
                solids.update(zip(names, solid))
                scenery.append((key.upper(), names))
            else:
                solids[key] = solid
        for key, solid in solids.items():
            text += solid.text(key) + "\n"
            many += len(solid.faces)
        write(f"assets/{name}.mesh", text)
        print(f"{name}: {len(solids)} solids, {many} triangles, {len(text) // 1024} KB")
    lines = ["//! Written by art/make_assets.py: change that, not this. The pieces of what", "//! is too large for one mesh, each drawn at the same place."]
    for key, names in scenery:
        inside = "".join(f'    "{one}",\n' for one in names)
        lines += ["", "#[rustfmt::skip]", f"pub const {key}: [&str; {len(names)}] = [", inside + "];"]
    write("src/scenery.rs", "\n".join(lines) + "\n")


def write(path, text):
    with open(path, "w", newline="\n") as file:
        file.write(text)


if __name__ == "__main__":
    main()
