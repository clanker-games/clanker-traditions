# Clanker Traditions

A 3D party game on Clanker Engine, an engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. It is made of rounds, each inspired by a game people somewhere really play. Each has a first playable version and a file in `docs/rounds/`: read that before changing the round. `docs/research.md` and `docs/games/` hold the games the others come from.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine`, `serde` and `physics` with its `3d` feature.

## The project

- The canvas is 640×360, and the window draws the 3D scene at its own size. Screenshots are ×2 unless `--scale` says otherwise.
- On the canvas the origin is top-left, +x is right, +y is down. In every round's scene +x is right, +y is toward the camera and +z is up. A unit is a sixteenth of a meter; times are seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `traditions` and `TITLE` `Traditions`: the pick screen, `src/menu.rs`, which `in_play` leaves out of the time played the launcher shows (A226 of the engine), or a round. `src/rounds.rs` lists the rounds, with a card for each, and is the one type that is any of them. `tuning.toml` holds the numbers and says what each is, a table a round; `start` there is where the game opens and `watch` has a bot play your seat, so `cargo sim run --set start=haka_pei --set watch=true` looks at a round.
- A round is a type that implements `Play` of `src/party.rs`, in a file of its own with its rules, its bots and its drawing. `party::step` runs any of them: the drum, the buttons, the next go. Bots answer with the same `Keys` a person holds. `src/walker.rs` is a player on the ground, `src/figure.rs` how players move and are drawn, on the engine's `people`: a round gives a `Stance` a seat and no rule reads the `Body` that follows it; and `src/hud.rs` what is written over the picture. To add a round: the file, its name in `src/lib.rs`, a card and a variant in `src/rounds.rs`, a table in `tuning.toml` and a line in `tests/rounds.rs`.
- It is played on phones too: `src/taps.rs` is what a finger on the picture does, and `docs/phone.md` the controls of each round, how large words and buttons have to be, and what a phone can draw. Read that before adding words, buttons or scenery.
- Logrolling came first and is on its own: `src/logrolling.rs`, `src/feet.rs` how a player walks on a log that turns, `src/bots.rs` its bots and `src/look.rs` its drawing.
- `src/esc_menu.rs` is the menu Esc opens, the rolling log the owner picked on 2026-12-31 (the engine's A201): a row is a side of the log, four of the toys stand on it in their own hats, whoever has won the most with their arms up, and the board on the water has everyone's wins. `cargo sim run --set start=logrolling --menu --shot end --window 1280x720` pictures it, and `--menu settings` its other rows.
- The look has a page, `docs/art.md`: read it before changing how anything is drawn. The colors and the meshes in `assets/`, and `src/scenery.rs`, are written by `python3 art/make_assets.py` from the shapes in `art/`: change those, not them. Then run `cargo run --release --example bake`, which writes `assets/baked.txt`; `tests/baked.rs` fails when it is old. `src/fx.rs` has the splashes, dust, confetti and crowds, none of it in the state.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. This one sets it, since a finger on the picture is the left mouse button. A game that turns its view with the mouse sets `Game::LOOK` instead, never both: the window holds the mouse, `input.look` is how far it moved in the step, there is no pointer, and scripts write a move as `~dx,dy`. The guide has the rest.
- A game in 3D, one whose `draw` opens a `d.scene(camera)`, sets `const GPU_SCENE: bool = true;` in its `impl Game` with its first scene, so the window draws it on the GPU, sharper and several times faster. A test in `tests/world.rs` fails without it. Put layers, lights and blends before the scene, since one after it sends the frame back to the CPU. `sim` and its screenshots are the CPU's either way, and F3 in the window says which drew. "Scenes" in the guide has the rest.
- Any other key, a letter say, and a gamepad's shoulders, triggers and right stick reach the game only as actions of its own, `Game::ACTIONS`: `Action::new("ult", "Ultimate").key(Bind::Q).pad(Bind::PadRB)`, read with `input.held(ULT)` and named in text as `{ult}`. The player rebinds them in the menu's `Controls`, so never write a key's name in the game's text. Scripts hold one by its name, `ult:10`. "Actions" in the guide has the rest.
- `tests/taps.rs` plays the game by fingers alone and holds that its words can be read on a phone.
- `tests/rounds.rs` holds what is true of every round: bots play goes that end, the better ones win more, and holding nothing wins nothing. `tests/logrolling.rs` holds logrolling's rules and what falls among bots come to, `tests/esc_menu.rs` the menu Esc opens, `tests/toys.rs` that boots stay where they are down, `tests/cost.rs` what a step costs, `tests/dependencies.rs` the dependencies, and `tests/world.rs` the assets folder and the view.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux, macOS and the browser from it, on a tag, by hand, or on a push to main that changes what is compiled.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture and `cargo sim sound --page` a page for the owner to hear and judge every sound on, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
