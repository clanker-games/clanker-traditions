//! The players no person plays. A bot presses the same keys a person does. It
//! sees where it stands late, and misjudges it by an amount of its own that
//! changes twice a second. Its skill, from 0 to 1, is drawn when the game
//! begins and stays with it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{BotTuning, steps};

/// The steps between two looks at where it stands, and between two misjudgings.
const LOOK: u32 = 6;
const MISJUDGE: u32 = 30;
/// The most looks back a bot keeps: half a second.
const KEPT: usize = 30;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bot {
    pub skill: f32,
    /// Where it stood across the log and how fast it went, newest last.
    pub seen: Vec<(f32, f32)>,
    /// How far off it thinks it stands.
    pub off: f32,
    /// What it holds: -1 is away from the camera, 1 toward it.
    pub key: i8,
}

impl Bot {
    pub fn new(skill: f32) -> Bot {
        Bot {
            skill,
            seen: Vec::new(),
            off: 0.0,
            key: 0,
        }
    }

    /// Forgets the last fall.
    pub fn settle(&mut self) {
        self.seen.clear();
        self.off = 0.0;
        self.key = 0;
    }

    /// One step, `tick` since the fall began, standing at `y` and going `vy`.
    /// `seat` staggers the bots, so they do not all look at once.
    pub fn think(
        &mut self,
        tick: u32,
        seat: usize,
        (y, vy): (f32, f32),
        tuning: &BotTuning,
        rng: &mut Rng,
    ) {
        self.seen.push((y, vy));
        if self.seen.len() > KEPT {
            self.seen.remove(0);
        }
        let between = |best: f32, worst: f32| best + (worst - best) * (1.0 - self.skill);
        if tick.is_multiple_of(MISJUDGE) {
            let off = between(tuning.sure, tuning.unsure);
            self.off = rng.range_f32(-1.0, 1.0) * off;
        }
        if (tick + seat as u32).is_multiple_of(LOOK) {
            let late = steps(between(tuning.quick, tuning.slow)) as usize;
            let (y, vy) = self.seen[self.seen.len().saturating_sub(1 + late)];
            let going = y + vy * tuning.look_ahead + self.off;
            self.key = if going > tuning.dead_zone {
                -1
            } else if going < -tuning.dead_zone {
                1
            } else {
                0
            };
        }
    }
}
