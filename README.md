# Clanker Traditions

A 3D party game made of short rounds, each inspired by a game that people somewhere really play: tipping a pole in Japan, sledding a volcano on banana trunks on Rapa Nui, sharing one pair of giant clogs in Indonesia. Think of a knockout show for a small crowd of friends, on Clanker Engine.

The name is a working title. Each round is a first playable version against seven bots, to find out which are fun before anything is added. The game opens on a screen to pick one.

The eight rounds: logrolling, haka pei, canal poles, mamba, the clog race, bo-taoshi, burning ball and the barrel.

- [docs/research.md](docs/research.md): start here. The strongest picks, what the engine can carry, and what to handle with care.
- [docs/rounds/](docs/rounds/): what each round is, how to play it and what is not known about it.
- [docs/games/](docs/games/): all 81 games, by kind of round, with sources.

## Playing it

Clone [clanker-engine](https://github.com/msholmesdev/clanker-engine) beside this folder, so that `../clanker-engine` is there, with Rust from [rustup.rs](https://rustup.rs). Then, in this folder:

```
cargo play
```

Up and down choose a round, `Z` or Space plays it, and Enter comes back. The line at the bottom says what the buttons do. R resets, and an edit to `tuning.toml` takes hold while it runs: `start` there opens the game on a round, and `watch` has a bot play for you.
