# Round plan: logrolling

Written 2026-12-22 and not built. The first round to make, chosen by the owner. Numbers marked *tried* come from simulated players on the engine's own physics, described under "What was tried". No person has played any of this.

## The round in one breath

Up to eight players stand on one huge floating log. The river turns it, their own steps turn it more, and it changes direction without asking. Stay on top. The last one dry wins the fall, and three falls make the round.

**The real game.** River crews of the northern United States and Canada walked floating timber during the log drives of the 1800s, then began to race each other on it. Two rollers share a log, spin it, stop it and reverse it. They may not touch each other or cross the middle, but kicking water in the other's face is fair. First off loses the fall, and a match is the best of three or five ([sources](../games/last-one-standing.md#logrolling)).

**What we keep:** the spinning and sudden stopping, the falls, the splash, no shoving.
**What we change:** eight on one log in place of two, a river that turns it, and no line across the middle.

## How it plays

1. **Set.** Everyone stands in a row along the top. Three beats of a drum. The log is still.
2. **Roll.** The river begins to turn the log, slowly, then faster over about 35 seconds, and swaps direction every few seconds. A creak and a ripple along the side come half a second before each swap.
3. **Fall.** Whoever slides past the waterline is out of this fall.
4. **Last one dry.** The log stops, the winner takes a bow, and all climb back on. Three falls.

**Scoring.** The last one dry gets as many points as there are players, the one before a point less, and so on. If the last two go in within a fifth of a second of each other, they share the win. Most points after three falls wins; a tie is settled by one more fall between those tied.

**Nobody sits out for long.** A fall lasts about 35 seconds (*tried*), so the wait is short.

## Controls

| Input | What it does |
|---|---|
| Up and down | Run across the log, against its turn or with it |
| Left and right | Step along the log, to find room |
| `a` | Hop: a moment without your feet on the log, so a sudden swap passes under you |
| `b` | Splash: kick water at a neighbor within two steps. For half a second their feet grip less. Then you wait three seconds |

Bodies bump, because they are solid, but there is no shove button. The splash is the only attack, as in the real game. The first playable version has only running, so that it can be judged alone.

## How the log works

This is the part that decides whether the round is any good.

- **Feet must push the log back.** The engine's usual way to walk a figure pushes it from outside, and friction then drags the log along with it, which is the wrong way (*tried*). So walking is a pair of forces: one moves the player over the log, and an equal kind of push, turned down to a set share, goes to the log at the foot. Both are calls the engine has.
- **Feet keep up by themselves, up to a limit.** While a direction is held, the player matches the log's turn and adds a walk on top, up to a top running speed. With nothing held they match a fifth of it, so standing still carries you off slowly and not at once.
- **The river, not the crowd, sets the pace.** With a light log and full-strength feet, the players' steps ran it away and everybody fell in the same second. A heavy log with softened feet spreads the falls out. The crowd is still felt: eight people running one way speed it up.
- **Falling.** Too far down the side, feet lose their grip, the figure goes limp and slides in. Under the waterline they are out. The engine has no floating, so the water is a flat surface with a splash, and the log hangs on a hinge at its middle.

## Numbers to start from

One unit is a sixteenth of a meter; a player is 20 units tall. All of these go in `tuning.toml`.

| What | Start | What changing it did (*tried*) |
|---|---|---|
| Log | 36 thick from middle to edge, 200 long | A thinner log, 28, ends a fall about 6 seconds sooner |
| Log's weight | 32 players | Light logs run away |
| Walk, top run | 40, 110 units a second | A quicker walk makes the first mistake come sooner |
| Share of a step the log feels | 0.4 | At 2 the first player is out at 16 seconds, not 24 |
| Feet matching with nothing held | 0.2 | At 0.4 a fall lasts 8 seconds longer |
| River | 35 to 75 units a second over 35 seconds | Reaching full speed in 20 seconds ends a fall at about 21 |
| River swaps | Every 3.5 to 6.5 seconds at first, 2 to 4 at full speed; one in four does not come | Not varied with the rest at these values |
| Feet's grip | 1.0, falling to 0.7 | Made little difference in an earlier try |

With these, over 30 falls of eight simulated players: the first is out at about 24 seconds, half are out by 31, and it ends at about 34. In one fall of the 30 did everybody go within two seconds.

## Camera, look and sound

- **One camera for all**, in front of the log and above it, with the whole log in view. It moves in as the players thin out. Everyone sees the same picture, so a phone or a couch works too.
- **The risk** is that sliding toward or away from the camera is hard to see. Two helps to try first: bark in broad stripes, so the turn shows, and a soft ring under your own feet that slides off center as you do.
- **Look.** Chunky figures in the engine's flat shaded style, a wide river, pines and a small crowd on the bank. The figures are our own.
- **Before the round,** a card: Logrolling, from the log drives of the United States and Canada, and one true fact.
- **Sound.** The log's rumble rises with its speed, which warns you without looking. A creak before a swap, a drum for the start, a splash for each fall.

## Players and bots

One to eight people, which is the most the engine takes. Empty places are filled with bots, so it can be played alone. Bots see the log about a quarter of a second late and make mistakes, each by its own amount. They are part of the game's state, so every player sees the same ones.

A match plays on the engine's rollback, as Land Ho! does. The physics is small: eight players and a log took about 0.04 milliseconds a step with its copy on the cloud machine, against the one millisecond the engine's guide asks a step to stay under.

## Building it, in order

1. **The log.** One log, running only, you and seven bots, in a window. *Done when* a person has played it and said whether staying on is fun. If it is not, nothing after it matters.
2. **The whole round.** Hop, splash, three falls, points, the card, the winner's bow. *Done when* a bot game runs from the card to the winner every time, and no bot skill wins or loses always.
3. **Together.** Up to eight people in a match. *Done when* the same match matches on two simulated machines with late inputs, and then on two real ones.
4. **Look and sound.** River, bank, crowd, bark, the rumble and the splash.

The menu that strings rounds together waits for a second round.

## As built

The first step is in the game, as `src/logrolling.rs`, `src/feet.rs` and `src/bots.rs`, with its numbers in `tuning.toml`. It differs from the plan in these ways.

- A player loses their footing where the log is steeper than `slip_slope`, and then tumbles, no longer held upright.
- The ripples on the far side of the log are hidden by it, so white arrows at both ends show the river about to turn and which way.
- The camera is higher than first drawn, so where you stand across the top can be seen.
- Falls follow one another with no count of three and no points: those are the second step. Someone who fell in can press `a` to start again and not wait for the bots.
- The sounds are presets of the engine that nobody has heard yet.

Among eight bots, over 12 falls, the first is in after 17 to 29 seconds and the fall is over after 31 to 40. The better half of the bots wins 102 of 120. A player who stands still is in about two seconds after the drum.

## The owner's choices

Each has a default, used unless the owner says otherwise.

1. **Three falls or one?** Default: three. One is quicker, but a single slip then ends your round.
2. **No shoving?** Default: right, only bumps and splashes, as in the real game. A shove is funnier at first and makes the log matter less.
3. **Do those who fell keep playing?** Default: no, they watch for the few seconds left. The other way: they splash from the water. That is livelier, but they can choose who wins.

## What was tried

On 2026-12-22, in a scratch copy of the engine at commit `e23e5f3`, outside this repository: a log on a hinge, eight upright figures, the walking rule above, and simulated players who react 0.17 to 0.33 seconds late and misjudge where they stand. Some 70 settings, 24 to 40 falls each. The same fall run twice gave the same result.

- The better simulated player of two won 23 falls of 30. The best of eight won 10 of 30, where luck alone would give about 4. So skill counts, and a crowd adds luck.
- **Not tried:** people, the camera, hopping, splashing, bumping along the log, a browser, or a match over a network. Simulated players misjudge in their own way, so the lengths of falls will change once people play.
- No change to the engine was needed for any of it.
