//! Clanker Traditions: party rounds, each inspired by a game people somewhere
//! really play. This file is the shell around them: the game the engine runs,
//! its tuning, and going from the pick screen to a round and back.
//!
//! - `rounds`: which rounds there are, with a card for each, and the one type
//!   that is any of them.
//! - `menu`: the pick screen.
//! - `esc_menu`: the menu Esc opens, a rolling log.
//! - `party`: what the rounds share: the drum, the buttons, places and wins.
//! - `taps`: what a finger on the picture does, on a phone.
//! - `walker`, `figure`, `hud`: a player on the ground, how players move and
//!   look, and what is written over the picture.
//! - `haka_pei`, `canal_poles`, `mamba`, `clog_race`, `bo_taoshi`, `burning_ball`, `barrel`: a round to a file, its rules, its bots and its drawing.
//! - `logrolling`, with `feet`, `bots` and `look`: the first round, which has
//!   files of its own for each.
//!
//! `docs/rounds/` holds the plan of each round. The numbers are in
//! `tuning.toml`, the assets in `assets/`, written by `art/make_assets.py`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod barrel;
pub mod bo_taoshi;
pub mod bots;
pub mod burning_ball;
pub mod canal_poles;
pub mod clog_race;
pub mod esc_menu;
pub mod feet;
pub mod figure;
pub mod fx;
pub mod haka_pei;
pub mod hud;
pub mod logrolling;
pub mod look;
pub mod mamba;
pub mod menu;
pub mod party;
pub mod rounds;
pub mod scenery;
pub mod taps;
pub mod walker;

use menu::{Menu, Tap};
use party::Keys;
use rounds::{CARDS, Round};

/// The canvas. The window draws the scene at its own size (A192).
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// Everyone in a round: the most players a match of the engine has.
pub const SEATS: usize = 8;

/// The numbers a person tunes while watching. `tuning.toml` is the only place
/// they live, and says what each is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game begins: `menu`, or the id of a round.
    pub start: String,
    /// A bot in your place too.
    pub watch: bool,
    pub party: PartyTuning,
    pub haka_pei: haka_pei::HakaPeiTuning,
    pub canal_poles: canal_poles::CanalPolesTuning,
    pub mamba: mamba::MambaTuning,
    pub clog_race: clog_race::ClogRaceTuning,
    pub bo_taoshi: bo_taoshi::BoTaoshiTuning,
    pub burning_ball: burning_ball::BurningBallTuning,
    pub barrel: barrel::BarrelTuning,
    pub log: LogTuning,
    pub feet: FeetTuning,
    pub river: RiverTuning,
    pub fall: FallTuning,
    pub bots: BotTuning,
}

/// What the rounds that share `party` share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartyTuning {
    pub beats: u32,
    pub beat: f32,
    pub rest: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogTuning {
    pub weight: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeetTuning {
    pub walk: f32,
    pub along: f32,
    pub top_run: f32,
    pub grip: f32,
    pub grip_late: f32,
    pub idle: f32,
    pub share: f32,
    pub slip_slope: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiverTuning {
    pub slow: f32,
    pub fast: f32,
    pub speed_up: f32,
    pub pull: f32,
    pub top_spin: f32,
    pub swap_every: f32,
    pub swap_chance: f32,
    pub warning: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FallTuning {
    pub beats: u32,
    pub beat: f32,
    pub dead_heat: f32,
    pub rest: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotTuning {
    pub quick: f32,
    pub slow: f32,
    pub sure: f32,
    pub unsure: f32,
    pub look_ahead: f32,
    pub dead_zone: f32,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// Seconds as steps.
pub fn steps(seconds: f32) -> u32 {
    (seconds * HZ as f32).round().max(0.0) as u32
}

/// A fact of a step, of whichever round is on.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Event {
    Log(logrolling::Event),
    Party(party::Event),
    Menu(MenuEvent),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MenuEvent {
    Chose { card: usize },
    Began { card: usize },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    Menu(Menu),
    Round(Round),
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub tuning: Tuning,
    pub rng: Rng,
    pub screen: Screen,
    /// The card last played, which the pick screen opens on.
    pub card: usize,
    /// What the first seat held on the last step, for the pick screen.
    pub prev: Input,
    /// Whether the pointer is a mouse and not a finger, for the cursor.
    pub mouse: bool,
}

impl World {
    /// A step in which the seats of `inputs`, from 0, are people's and every
    /// other is a bot's: with none, eight bots.
    pub fn step_with(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        let input = inputs.first().copied().unwrap_or(Input::NONE);
        let pressed = input.newly_pressed(&self.prev);
        let prev = self.prev;
        self.prev = input;
        self.mouse = taps::is_mouse(self.mouse, &input, &prev);
        match &mut self.screen {
            Screen::Menu(menu) => {
                let tap = taps::began(&input, &prev).and_then(menu::tapped);
                let was = menu.chosen;
                let moved = menu.step(Keys::of(&input));
                if let Some(Tap::Row(card)) = tap {
                    menu.chosen = card;
                }
                if moved || menu.chosen != was {
                    let card = menu.chosen;
                    events.push(Event::Menu(MenuEvent::Chose { card }));
                }
                if pressed.a || pressed.start || tap == Some(Tap::Play) {
                    let card = menu.chosen;
                    self.begin(card);
                    events.push(Event::Menu(MenuEvent::Began { card }));
                }
            }
            Screen::Round(round) => {
                let mut seats = [Input::NONE; SEATS];
                let people = inputs.len().min(SEATS);
                seats[..people].copy_from_slice(&inputs[..people]);
                seats[0] = taps::held(&input, &prev, round);
                if pressed.start || seats[0].start && !input.start {
                    self.screen = Screen::Menu(Menu::new(self.card));
                    return;
                }
                let people = if self.tuning.watch { 0 } else { people };
                round.step(&self.tuning, &seats[..people], events);
            }
        }
    }

    /// Goes to the round of `CARDS[card]`.
    pub fn begin(&mut self, card: usize) {
        let seed = u64::from(self.rng.u32());
        self.card = card;
        self.screen = Screen::Round(Round::new(card, seed, &self.tuning));
    }

    /// The round being played, if the pick screen is not up.
    pub fn round(&self) -> Option<&Round> {
        match &self.screen {
            Screen::Round(round) => Some(round),
            Screen::Menu(_) => None,
        }
    }
}

impl Game for World {
    const NAME: &'static str = "traditions";
    const TITLE: &'static str = "Traditions";
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));
    const MENU: MenuLook = esc_menu::LOOK;
    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    const GPU_SCENE: bool = true;
    /// A finger on the picture is the mouse: see `taps`.
    const POINTER: bool = true;

    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "people.mesh",
            bytes: include_bytes!("../assets/people.mesh"),
        },
        AssetFile {
            name: "logrolling.mesh",
            bytes: include_bytes!("../assets/logrolling.mesh"),
        },
        AssetFile {
            name: "haka_pei.mesh",
            bytes: include_bytes!("../assets/haka_pei.mesh"),
        },
        AssetFile {
            name: "canal_poles.mesh",
            bytes: include_bytes!("../assets/canal_poles.mesh"),
        },
        AssetFile {
            name: "mamba.mesh",
            bytes: include_bytes!("../assets/mamba.mesh"),
        },
        AssetFile {
            name: "clog_race.mesh",
            bytes: include_bytes!("../assets/clog_race.mesh"),
        },
        AssetFile {
            name: "bo_taoshi.mesh",
            bytes: include_bytes!("../assets/bo_taoshi.mesh"),
        },
        AssetFile {
            name: "burning_ball.mesh",
            bytes: include_bytes!("../assets/burning_ball.mesh"),
        },
        AssetFile {
            name: "barrel.mesh",
            bytes: include_bytes!("../assets/barrel.mesh"),
        },
        AssetFile {
            name: "menu.mesh",
            bytes: include_bytes!("../assets/menu.mesh"),
        },
        AssetFile {
            name: "baked.txt",
            bytes: include_bytes!("../assets/baked.txt"),
        },
        AssetFile {
            name: "surfaces.txt",
            bytes: include_bytes!("../assets/surfaces.txt"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let start = tuning.start.clone();
        let mut world = World {
            tuning,
            rng: Rng::new(seed),
            screen: Screen::Menu(Menu::new(0)),
            card: 0,
            prev: Input::NONE,
            mouse: false,
        };
        if start != "menu" {
            match CARDS.iter().position(|card| card.id == start) {
                Some(card) => world.begin(card),
                None => panic!("tuning.toml: `start` is {start:?}, which is no round's id"),
            }
        }
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_with(&[*input], events);
    }

    fn draw(&self, d: &mut DrawList) {
        match &self.screen {
            Screen::Menu(menu) => menu.draw(d),
            Screen::Round(round) => round.draw(&self.tuning, d),
        }
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        esc_menu::draw(self, menu, d);
    }

    /// The window hides the system's cursor over a game that reads the mouse.
    /// This one shows only where there is something to click, and never under a
    /// finger.
    fn draw_cursor(&self, _seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        let clicks = self.round().is_none_or(|round| round.offer().is_some());
        let Some((x, y)) = pointer.filter(|_| self.mouse && clicks) else {
            return;
        };
        let tip = vec2(x as f32, y as f32);
        for (grow, color) in [(2.0, look::INK_DARK), (0.0, look::INK)] {
            d.triangle(
                tip - vec2(grow, grow * 2.0),
                tip + vec2(-grow, 15.0 + grow),
                tip + vec2(11.0 + grow, 10.0 + grow),
                color,
            )
            .tag("cursor", 0);
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.round().map_or(Ok(()), Round::check)
    }

    fn sound(event: &Event) -> Option<&'static str> {
        use logrolling::Event as Log;
        match event {
            Event::Log(Log::Beat { .. }) => Some("drum"),
            Event::Log(Log::SwapComing { .. }) => Some("creak"),
            Event::Log(Log::Splashed { .. }) => Some("splash"),
            Event::Log(Log::Won { .. }) => Some("win"),
            Event::Log(Log::Slipped { .. }) => None,
            Event::Party(event) => party::sound(event),
            Event::Menu(MenuEvent::Chose { .. }) => Some("choose"),
            Event::Menu(MenuEvent::Began { .. }) => Some("drum"),
        }
    }

    /// The launcher's time played leaves out the pick screen (A226 of the
    /// engine). The rest after a go is play: the next one begins by itself.
    fn in_play(&self, _seat: u32) -> bool {
        self.round().is_some()
    }

    fn goals(&self, goals: &mut Goals) {
        let round = self.round();
        goals.reach("in_a_round", round.is_some());
        goals.reach("out", round.is_some_and(|round| !round.is_in(0)));
        goals.reach("over", round.is_some_and(Round::over));
        goals.reach("won", round.is_some_and(|round| round.wins()[0] > 0));
    }
}
