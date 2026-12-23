# Round plan: canal poles

Built 2026-12-23 as a first playable version. Nobody has played it: what is said of how it goes comes from bots.

**In one breath.** A race over a wide canal planted with tall poles. Your weight tips the one you are on; climb while it goes, and leap to the next before it drops you in.

**The real game.** In Friesland a jumper runs down a ramp, leaps onto one very tall pole that stands in a canal, climbs it as it tips, and jumps off onto the far bank ([sources](../games/races.md#canal-pole-vaulting)). **What we keep:** the climb against the clock of a falling pole. **What we change:** a whole forest of poles, and everybody at once.

## How it plays

| Button | What it does |
|---|---|
| Arrows | Run on the bank, lean on a pole, aim the leap, swim |
| `a` | Leap |

- You climb by yourself. A pole you have touched falls within about two seconds, whether you stay or not, and is then gone for everyone.
- The pole you would leap to is pale, and turns bright yellow once you would reach it. Leaping early falls short. Leaping late starts you low on the next one.
- In the water you swim, slowly, and can climb any pole that still stands. Nobody is out: the last are just late.
- The first on the far bank wins. The others have eight more seconds to come home.

## How bots come out

Forty goes, half the bots good and half poor: the first is home after about 18 seconds, it is over after 22 to 26, and the good half won all 40. So there is little luck in it. In a go among eight, about 23 falls into the water. A player who holds nothing never leaves the bank.

## Not known, and the owner's to say

- Whether the yellow pole makes it too easy. Without it, leaping is a guess of the eye.
- Whether two seconds on a pole is tense or hurried. `topple` in `tuning.toml` is that number.
