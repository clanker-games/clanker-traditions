# On a phone

The game is played on a phone held sideways, in its browser. The engine draws the controller (A152, A157, "Touch" in its guide): a d-pad and Start in the black bar on the left, `A`, `B` and the menu in the one on the right. The game adds what a finger does on the picture itself, in `src/taps.rs`, and its words are large enough to read there.

Nobody has played it on a phone yet, so `Game::TOUCH` is still `Untried`. Set it to `Controller` once somebody has.

## What the fingers do

| Round | Left thumb, on the d-pad | Right thumb |
|---|---|---|
| Pick screen | Up and down choose | A tap on a round chooses it, a tap on PLAY plays it |
| Logrolling | Up and down run, left and right walk | Nothing |
| Haka pei | Left and right lean | Tap to hop |
| Canal poles | Aim | Tap to leap |
| Mamba | Run | Tap to dash |
| Clog race | Tap the left half of the picture for the left foot | Tap the right half for the right foot, `A` hops |
| Bo-taoshi | Run, or hang to a side | Tap to jump and grab, `B` shoves and kicks |
| Burning ball | Run | Tap to strike |
| The barrel | Run | Tap to swing, `B` hops |

- A tap anywhere on the right half of the picture is `A`, so the button need not be looked for. The buttons themselves work too.
- Once you are out or the go is over, two large buttons take you to the next go or to the pick screen. Start does the second at any time.
- The mouse does what a finger does.
- On a screen of 16:9, with no bars, the engine lays its controller over the picture's corners, and over part of those two buttons. Phones are longer than that.

## Rules for what is drawn

- The canvas is 640×360, and on a phone held sideways one of its pixels is about one of the browser's. The engine's font is 8 high: words needed to play are drawn at twice that or more, at most 39 letters to a line (`hud::WIDEST`). `tests/taps.rs` fails otherwise.
- What is tapped is at least 36 high and 200 wide.
- Of the picture, keep clear for the words: the top 54 rows, and the bottom 26, or 48 until three seconds into a go. Once you are out the bottom 54 hold the buttons.
- The thumbs lie over the outer sixth of the picture on each side. Nothing to be read goes there but in the bar at the bottom.

## What it costs to draw

Counted over the first 40 seconds of a round of bots, at its fullest frame, on 2026-12-23, with the wooden toys. The processor's times are of the game built for a browser (wasm32) and run in Node on a cloud machine, not on a phone: the middle step, and the middle list of what to draw.

| Round | Things in the scene | Triangles | Of them casting a shadow | A step, ms | A list, ms |
|---|---|---|---|---|---|
| Logrolling | 275 | 27,776 | 11,914 | 0.12 | 0.04 |
| Haka pei | 976 | 58,789 | 12,866 | 0.01 | 0.09 |
| Canal poles | 523 | 56,876 | 21,290 | 0.01 | 0.02 |
| Mamba | 234 | 24,748 | 15,826 | 0.01 | 0.01 |
| Clog race | 389 | 44,204 | 13,498 | 0.01 | 0.02 |
| Bo-taoshi | 278 | 28,706 | 11,214 | 0.01 | 0.02 |
| Burning ball | 379 | 22,326 | 0 | 0.01 | 0.03 |
| The barrel | 487 | 46,022 | 20,442 | 0.01 | 0.03 |
| Pick screen | 91 | 15,348 | 12,902 | 0.01 | 0.01 |

Since 2026-12-25 the players move on the engine's people: 16 more things in the scene, the same triangles, and on a cloud machine, not in a browser, about 0.015 ms more a step. The table has not been counted again.

The processor has next to nothing to do, so what a phone spends is its GPU's: filling the picture, the shadows and the soft light. The 10 to 20 ms a frame that a machine with no graphics card takes is not a phone's: its browser draws on its GPU, by WebGL2 at the least. **No phone has been timed**, so the 70,000 triangles a frame of `docs/art.md` is a guess for a phone, and haka pei and canal poles, which stand near it, are the first to look at if one is slow. Effects over the whole picture, a glow say, cost by its size and not by the scene, so one a round.
