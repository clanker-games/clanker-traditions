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

## Rules for what is drawn

- The canvas is 640×360, and on a phone held sideways one of its pixels is about one of the browser's. The engine's font is 8 high: words needed to play are drawn at twice that or more, at most 39 letters to a line (`hud::WIDEST`). `tests/taps.rs` fails otherwise.
- What is tapped is at least 36 high and 200 wide.
- Of the picture, keep clear for the words: the top 54 rows, and the bottom 26, or 48 until three seconds into a go. Once you are out the bottom 54 hold the buttons.
- The thumbs lie over the outer sixth of the picture on each side. Nothing to be read goes there but in the bar at the bottom.
