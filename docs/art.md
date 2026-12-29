# What the game looks like

**Painted wooden toys, each round a toy town of the place its game comes from.** Everything is turned, carved or cut from a few big shapes, painted in flat cheerful colors, and lit by one warm sun.

## The players

Eight toys with big heads, mittens and boots (`art/people.py`, `src/figure.rs`). A seat has a color and a hat of its own, so that you find yourself by shape as well as by color:

| Seat | Color | Hat |
|---|---|---|
| 1 | Red | Bobble hat |
| 2 | Blue | Cap with a peak |
| 3 | Yellow | Sun hat |
| 4 | Purple | Hood with ears |
| 5 | Orange | Acorn cup |
| 6 | Teal | Cap with a crest of spikes |
| 7 | Pink | Two buns |
| 8 | White | Paper crown |

- In a round of teams the shirt is the team's and the hat stays the seat's.
- Nobody wears the dress of a people whose game it is, and no hat is one of theirs. They are visitors, the same eight in every country.
- They look up a little, since every camera is above them.

### How they move

They move on the engine's people ("People" in its guide), and their way of moving is the game's own: toys of wood, not persons.

- **They patter.** Short quick steps with flat boots, the weight thrown from side to side, the whole body turned after the leg that is ahead, and the head a little late, as on a spring. The numbers are `WALK` in `src/figure.rs`.
- **Nothing bends.** An arm is one piece, and a leg is a peg with a boot on it that slides in and out of the body, so a boot reaches where it stands. No elbows, no knees.
- **A boot that is down stays where it is**: on the ground, on the barrel's lid as that tilts, on the log's bark as that turns, in its strap on the plank. One that is up never goes back.
- **They fall over like a board**, knock on the ground, and rock up again. They do not go limp.
- **Hands hold what they hold.** The club and the stick go on from the mitten, and on a pole a hand stays while the body goes up past it.

A round says how a player stands, a `Stance`, from what its rules have; `Body` follows it a step at a time and is in the state, so that everyone sees the same; `Toy` is the pieces, to draw. No rule reads a body, and `tests/toys.rs` holds all of this. A new move is a `Doing`.

## The places

| Round | Place | What to keep out |
|---|---|---|
| Logrolling | A river in the north woods, on the day of a roleo | |
| Haka pei | A green volcano over the sea on Rapa Nui, dry walls of lava and banana plants | Statues, body paint |
| Canal poles | A canal in Friesland: mills, farms, cows, ducks | |
| Mamba | A school yard in South Africa, jacarandas in flower | |
| Clog race | A village street in Indonesia on the seventeenth of August, in red and white | |
| Bo-taoshi | A school's sports day in Japan, under cherry trees | |
| Burning ball | A street of adobe houses in Michoacán at night | Sun signs, and any other sign of the Purépecha |
| The barrel | A Danish town square in the snow, at Fastelavn | Any cat in or on the barrel |

## Rules

- **Play reads first.** The players and what they play with are the brightest and most saturated things in the picture; the ground under them is quiet, and what is behind is hazed. Never hide a rule behind a prettier look: a pole in reach is bright yellow and glows, a worn plank is cracked, wet grass is dark.
- **The rules own the shapes.** What a round collides with keeps its size. A mesh is drawn to the rules' numbers, never the other way round, and nothing in `src/fx.rs` is in the state. The players' bodies are, and no rule reads them.
- **One light.** `LIGHT`, `WARM`, `COOL` and `CORNERS` in `src/look.rs` are every day's sun. Burning ball alone has its own: the ball.
- **Shade is violet, never black**, and a lit side leans to yellow. The ramps in `art/kit.py` do it.
- **A few tones of one thing**, a lawn or a street, are written with `alike(...)`, so they keep one ramp.
- **Somebody watches.** Every round has a small crowd that bobs, and jumps when it is over.

## How it is made

1. The shapes are Python: `art/kit.py` has the lathe, the box, the leaf and the colors, `art/nature.py` trees and water, and each round a file. `python3 art/make_assets.py` writes `assets/*.mesh`, `assets/palette.txt` and `src/scenery.rs`.
2. `cargo run --release --example gallery -- out/look.png seat_0 mill_sails` draws any of them large.
3. `cargo run --release --example bake` works out the soft shade in corners and under trees, `assets/baked.txt`. Run it when a mesh or a place has changed: a test says so.

The engine holds 32 colors. A mesh gets every other one by a nudge of hue and lightness, which `paint` works out from a plain `#rrggbb`, so write the color you want.

## What it may cost

A round draws at most 60,000 triangles a frame, and its list is built in about 0.1 ms. Haka pei and canal poles stand near the first, so take something out before you put more in there: far trees, tufts and the crowd go first.

| | Triangles a frame, before and now | Picture without a graphics card, ms |
|---|---|---|
| Pick screen | 800, 15,300 | 3.6, 22.5 |
| Logrolling | 3,700, 26,900 | 4.6, 17.8 |
| Haka pei | 4,700, 58,800 | 3.1, 20.0 |
| Canal poles | 11,500, 56,200 | 4.8, 15.7 |
| Mamba | 1,300, 23,600 | 5.6, 11.0 |
| Clog race | 5,300, 43,600 | 4.8, 10.4 |
| Bo-taoshi | 1,900, 28,200 | 4.8, 9.5 |
| Burning ball | 4,200, 22,300 | 17.4, 13.6 |
| The barrel | 8,000, 46,000 | 8.1, 16.1 |

The times are the middle of 15 frames at 640×360 on a cloud machine with four cores, a release build, drawn as `sim` and the tests draw. A window draws on the graphics card instead. Nobody has measured that, or a phone, yet.
