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

Counted over the first 40 seconds of a round of bots, at its fullest frame, on 2026-12-23, before the art pass. The processor's times are of the game built for a browser (wasm32) and run in Node on a cloud machine, not on a phone: the middle step, and the middle list of what to draw.

| Round | Things in the scene | Triangles | Of them casting a shadow | A step, ms | A list, ms |
|---|---|---|---|---|---|
| Logrolling | 179 | 4,152 | 1,244 | 0.12 | 0.01 |
| Haka pei | 382 | 4,700 | 1,308 | 0.01 | 0.04 |
| Canal poles | 318 | 11,776 | 1,968 | 0.01 | 0.03 |
| Mamba | 100 | 1,316 | 876 | 0.01 | 0.01 |
| Clog race | 432 | 5,300 | 2,064 | 0.01 | 0.02 |
| Bo-taoshi | 152 | 1,940 | 876 | 0.01 | 0.01 |
| Burning ball | 341 | 4,208 | none | 0.01 | 0.03 |
| The barrel | 659 | 8,000 | 4,368 | 0.01 | 0.06 |
| Pick screen | 65 | 780 | 780 | 0.01 | 0.01 |

The processor has next to nothing to do, so what a phone spends is its GPU's: filling the picture, soft shadows and the glow. No phone has been timed. Until one is, a round stays under **40,000 triangles, 1,000 things and 10,000 triangles that cast a shadow**, which is a careful guess and no measurement: give scenery `.no_shadow()`, and put many small things in one mesh in place of many blocks. Glow and other effects over the whole picture cost by its size and not by the scene, so one a round.
