# Clanker Traditions

A 3D party game made of short rounds, each inspired by a game that people somewhere really play: tipping a pole in Japan, sledding a volcano on banana trunks on Rapa Nui, sharing one pair of giant clogs in Indonesia. Think of a knockout show for a small crowd of friends, on Clanker Engine.

The name is a working title. The first round, logrolling, has a first playable version: one log, you and seven bots, running only. The rest is the idea and the research.

- [docs/research.md](docs/research.md): start here. The strongest picks, what the engine can carry, and what to handle with care.
- [docs/rounds/logrolling.md](docs/rounds/logrolling.md): the plan for the first round.
- [docs/games/](docs/games/): all 81 games, by kind of round, with sources.

## Next

Logrolling comes first. Its first playable version is here, to find out whether staying on the log is fun before anything is added to it.

## Playing it

Clone [clanker-engine](https://github.com/msholmesdev/clanker-engine) beside this folder, so that `../clanker-engine` is there, with Rust from [rustup.rs](https://rustup.rs). Then, in this folder:

```
cargo play
```

Up and down run on the log, left and right walk along it. Run against the roll: when the bark comes toward you, press up. White arrows on the water by the log's ends show the river about to turn, and which way. The last one dry wins, and `Z` or Space starts the next fall. R resets, and an edit to `tuning.toml` takes hold while it runs.
