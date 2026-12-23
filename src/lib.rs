//! Clanker Traditions: party rounds, each inspired by a game people somewhere
//! really play. There is one so far, logrolling, and this file is the shell
//! around it: the game the engine runs, its tuning and what it draws over the
//! picture. A round is a module of its own.
//!
//! - `logrolling`: the log, the river, falling in, and who won.
//! - `feet`: how a player walks on something that turns under them.
//! - `bots`: the players no person plays.
//! - `look`: the river, the log and the figures, in 3D.
//!
//! `docs/rounds/logrolling.md` is the round's plan. The numbers are in
//! `tuning.toml`, the assets in `assets/`, written by `art/make_assets.py`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod bots;
pub mod feet;
pub mod logrolling;
pub mod look;

pub use logrolling::{Event, Logrolling, Phase, Roller, Standing};

/// The canvas. The window draws the scene at its own size (A192).
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// Everyone on the log: the most players a match of the engine has.
pub const SEATS: usize = 8;

/// The numbers a person tunes while watching. `tuning.toml` is the only place
/// they live, and says what each is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub log: LogTuning,
    pub feet: FeetTuning,
    pub river: RiverTuning,
    pub fall: FallTuning,
    pub bots: BotTuning,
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

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub tuning: Tuning,
    pub round: Logrolling,
}

impl World {
    /// A step in which the seats of `inputs`, from 0, are people's and every
    /// other is a bot's: with none, eight bots.
    pub fn step_with(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        self.round.step(&self.tuning, inputs, events);
    }

    pub fn camera(&self) -> Camera3 {
        look::camera()
    }
}

impl Game for World {
    const NAME: &'static str = "traditions";
    const TITLE: &'static str = "Clanker Traditions";
    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    const GPU_SCENE: bool = true;

    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "river.mesh",
            bytes: include_bytes!("../assets/river.mesh"),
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
        let round = Logrolling::new(seed, &tuning);
        World { tuning, round }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_with(&[*input], events);
    }

    fn draw(&self, d: &mut DrawList) {
        look::draw(&self.round, &self.tuning, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.round.check()
    }

    fn sound(event: &Event) -> Option<&'static str> {
        match event {
            Event::Beat { .. } => Some("drum"),
            Event::SwapComing { .. } => Some("creak"),
            Event::Splashed { .. } => Some("splash"),
            Event::Won { .. } => Some("win"),
            Event::Slipped { .. } => None,
        }
    }

    fn goals(&self, goals: &mut Goals) {
        let round = &self.round;
        goals.reach("fell_in", !round.rollers[0].is_dry());
        goals.reach(
            "third_or_better",
            round.rollers[0].is_dry() && round.dry() <= 3,
        );
        goals.reach("won", round.wins[0] > 0);
    }
}
