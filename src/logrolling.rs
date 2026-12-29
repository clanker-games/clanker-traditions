//! Logrolling: up to eight stand on one log, the river turns it and changes its
//! mind, their feet turn it more, and the last one dry wins the fall.
//!
//! The log lies along x, across the picture. +y is toward the camera and z is
//! up, so on its top a player runs away from the camera or toward it. It turns
//! on a hinge along its middle, since nothing floats in the engine, and the
//! water is a height: a player under it is out.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::bots::Bot;
use crate::feet::{self, Stride};
use crate::figure::Body;
use crate::{SEATS, Tuning, look, steps};

/// A meter is 16 units.
pub const UNITS_PER_METER: f32 = 16.0;
pub const GRAVITY: f32 = 400.0;

/// The log: `art/make_assets.py` draws it by the same numbers.
pub const LOG_RADIUS: f32 = 36.0;
pub const LOG_LENGTH: f32 = 200.0;
/// The middle of the log, which it turns about.
pub const AXLE: Vec3 = vec3(0.0, 0.0, 0.0);
/// The water's height.
pub const WATER: f32 = -8.0;

/// A player is a capsule.
pub const RADIUS: f32 = 5.0;
pub const HEIGHT: f32 = 20.0;

/// The log's body and its players', by seat.
pub const LOG: u32 = 0;
pub const fn roller_id(seat: usize) -> u32 {
    1 + seat as u32
}

/// A fact the round emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The drum before a fall, `left` beats to go after it.
    Beat { left: u32 },
    /// The river will turn the other way.
    SwapComing { toward_camera: bool },
    /// A player lost their footing.
    Slipped { seat: usize },
    /// A player is in the water, and `place`th.
    Splashed { seat: usize, place: u32 },
    /// The fall is over. A dead heat has more than one winner.
    Won { seats: Vec<usize> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// The drum, with the log still.
    Ready,
    Rolling,
    /// One is left, or none: a dead heat waits to be seen.
    Closing,
    Over,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    Up,
    /// Off their feet, on the way down.
    Slipping,
    /// In the water since a tick of the fall.
    Wet {
        since: u32,
        place: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roller {
    pub standing: Standing,
    /// What they hold: along the log, and across it.
    pub keys: (i8, i8),
    /// Where they are, and in the water where they went in.
    pub pos: Vec3,
    /// How far they have run over the bark toward the camera, and how far round
    /// from the log's top they are, for their bodies.
    pub trod: f32,
    pub around: f32,
    /// Toward the camera or away from it, whichever way they last ran.
    pub faces_camera: bool,
    /// How level the log is under them: 1 on its top.
    pub level: f32,
}

impl Roller {
    pub fn is_dry(&self) -> bool {
        !matches!(self.standing, Standing::Wet { .. })
    }

    pub fn place(&self) -> Option<u32> {
        match self.standing {
            Standing::Wet { place, .. } => Some(place),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct River {
    /// The way it runs, 1 toward the camera and -1 away, and the way it will.
    pub way: f32,
    pub next_way: f32,
    /// The tick of the fall it changes at.
    pub change_at: u32,
    /// How fast it runs now, and how far it has run, for the drawing.
    pub speed: f32,
    pub run: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Logrolling {
    pub rng: Rng,
    pub physics: Physics3,
    pub phase: Phase,
    /// Which fall this is, from 1, and the ticks since it and its phase began.
    pub fall: u32,
    pub tick: u32,
    pub phase_tick: u32,
    pub rollers: Vec<Roller>,
    /// One for each seat, for whenever no person plays it.
    pub bots: Vec<Bot>,
    pub river: River,
    /// Falls won, by seat, and who won the last one.
    pub wins: Vec<u32>,
    pub winners: Vec<usize>,
    pub prev_press: bool,
    /// How each player is seen, by seat. No rule reads it.
    pub bodies: Vec<Body>,
}

impl Logrolling {
    pub fn new(seed: u64, tuning: &Tuning) -> Logrolling {
        let mut rng = Rng::new(seed);
        let bots = (0..SEATS).map(|_| Bot::new(rng.f32())).collect();
        let mut round = Logrolling {
            rng,
            physics: Physics3::new(UNITS_PER_METER, vec3(0.0, 0.0, -GRAVITY)),
            phase: Phase::Ready,
            fall: 0,
            tick: 0,
            phase_tick: 0,
            rollers: Vec::new(),
            bots,
            river: River {
                way: 1.0,
                next_way: 1.0,
                change_at: 0,
                speed: 0.0,
                run: 0.0,
            },
            wins: vec![0; SEATS],
            winners: Vec::new(),
            prev_press: false,
            bodies: Vec::new(),
        };
        round.climb_on(tuning);
        round
    }

    /// Everyone back on top of a still log, for the next fall.
    fn climb_on(&mut self, tuning: &Tuning) {
        self.fall += 1;
        self.tick = 0;
        self.enter(Phase::Ready);
        self.winners.clear();
        self.river.way = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        self.river.next_way = self.river.way;
        self.river.speed = 0.0;
        self.river.change_at = 0;
        self.bots.iter_mut().for_each(Bot::settle);

        let mut physics = Physics3::new(UNITS_PER_METER, vec3(0.0, 0.0, -GRAVITY));
        let player = Shape3::Capsule {
            radius: RADIUS,
            height: HEIGHT,
        };
        self.rollers.clear();
        for seat in 0..SEATS {
            // Each fall moves everyone along, so nobody owns the end of the log.
            let spot = (seat * 3 + self.fall as usize + 2) % SEATS;
            let x = ((spot as f32 + 0.5) / SEATS as f32 - 0.5) * LOG_LENGTH;
            let pos = vec3(x, 0.0, LOG_RADIUS + HEIGHT / 2.0);
            physics.add(
                roller_id(seat),
                NewBody3::dynamic(player.clone(), pos)
                    .friction(0.0)
                    .upright(),
            );
            self.rollers.push(Roller {
                standing: Standing::Up,
                keys: (0, 0),
                pos,
                trod: 0.0,
                around: 0.0,
                faces_camera: true,
                level: 1.0,
            });
        }
        let weight = physics.mass(roller_id(0)).unwrap_or(1.0) * tuning.log.weight;
        let shape = Shape3::Cylinder {
            radius: LOG_RADIUS,
            height: LOG_LENGTH,
        };
        let volume = std::f32::consts::PI * LOG_RADIUS * LOG_RADIUS * LOG_LENGTH;
        let lying = Turn3::about(vec3(0.0, 1.0, 0.0), std::f32::consts::FRAC_PI_2);
        physics.add(
            LOG,
            NewBody3::dynamic(shape, AXLE)
                .turn(lying)
                .density(weight / volume)
                .friction(0.0),
        );
        physics.hinge(LOG, None, AXLE, vec3(1.0, 0.0, 0.0), None);
        self.physics = physics;
        let bodies = (0..SEATS).map(|seat| Body::new(&look::stance(self, seat)));
        self.bodies = bodies.collect();
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_tick = 0;
    }

    /// What is offered beside the other rounds, once you are in or it is over.
    pub fn offer(&self) -> Option<&'static str> {
        let playing = self.phase == Phase::Rolling;
        crate::hud::offer(self.phase == Phase::Over, playing, self.rollers[0].is_dry())
    }

    /// The players not in the water.
    pub fn dry(&self) -> usize {
        self.rollers.iter().filter(|roller| roller.is_dry()).count()
    }

    /// How fast the bark on the log's top goes toward the camera.
    pub fn spin(&self) -> f32 {
        self.physics
            .body(LOG)
            .map_or(0.0, |log| -log.spin.x * LOG_RADIUS)
    }

    /// Whether the ripples show a change of the river.
    pub fn warns(&self, tuning: &Tuning) -> bool {
        self.phase == Phase::Rolling
            && self.river.way != self.river.next_way
            && self.tick + steps(tuning.river.warning) >= self.river.change_at
    }

    /// How far into the river's speeding up the fall is, from 0 to 1.
    fn late(&self, tuning: &Tuning) -> f32 {
        let ready = steps(tuning.fall.beat) * tuning.fall.beats;
        let rolled = self.tick.saturating_sub(ready) as f32 * DT;
        (rolled / tuning.river.speed_up.max(DT)).min(1.0)
    }

    /// One step. `inputs` has the seats people play, from 0; a bot plays every
    /// other seat, and any that is away.
    pub fn step(&mut self, tuning: &Tuning, inputs: &[Input], events: &mut Vec<Event>) {
        let press = inputs.iter().any(|input| input.a || input.start);
        let pressed = press && !self.prev_press;
        self.prev_press = press;

        match self.phase {
            Phase::Ready => {
                let beat = steps(tuning.fall.beat).max(1);
                if self.phase_tick.is_multiple_of(beat)
                    && self.phase_tick / beat < tuning.fall.beats
                {
                    let left = tuning.fall.beats - 1 - self.phase_tick / beat;
                    events.push(Event::Beat { left });
                }
                if self.phase_tick >= beat * tuning.fall.beats {
                    self.enter(Phase::Rolling);
                    self.river.change_at = self.tick + self.until_change(tuning);
                }
            }
            Phase::Rolling | Phase::Closing => {}
            Phase::Over => {
                if pressed && self.phase_tick > steps(0.5)
                    || self.phase_tick >= steps(tuning.fall.rest)
                {
                    self.climb_on(tuning);
                    return;
                }
            }
        }
        // Someone who fell in need not wait for the bots.
        let people = inputs.iter().enumerate().filter(|(_, input)| !input.away);
        let waiting = |(seat, _): (usize, &Input)| match self.rollers[seat].standing {
            Standing::Wet { since, .. } => self.tick > since + steps(0.5),
            _ => false,
        };
        if pressed
            && self.phase == Phase::Rolling
            && people.clone().count() > 0
            && people.clone().all(waiting)
        {
            self.climb_on(tuning);
            return;
        }

        self.run_river(tuning, events);
        self.walk(tuning, inputs);
        self.physics.step();
        self.fall_in(tuning, events);
        self.finish(tuning, events);
        self.tick += 1;
        self.phase_tick += 1;
        self.tread();
        let mut bodies = std::mem::take(&mut self.bodies);
        for (seat, body) in bodies.iter_mut().enumerate() {
            body.step(&look::stance(self, seat));
        }
        self.bodies = bodies;
    }

    /// How far everyone went over the bark in this step: by themselves, and by
    /// as much as it turned under them.
    fn tread(&mut self) {
        let turned = self.spin() * DT;
        for (seat, roller) in self.rollers.iter_mut().enumerate() {
            let Some(body) = self.physics.body(roller_id(seat)) else {
                continue;
            };
            let around = look::round(body.pos.y);
            roller.trod += (around - roller.around) * LOG_RADIUS - turned;
            roller.around = around;
        }
    }

    /// Ticks to the river's next change: less as it speeds up.
    fn until_change(&mut self, tuning: &Tuning) -> u32 {
        let late = self.late(tuning);
        let seconds = tuning.river.swap_every * self.rng.range_f32(0.7, 1.3) * (1.0 - 0.35 * late);
        self.river.next_way = if self.rng.chance(tuning.river.swap_chance) {
            -self.river.way
        } else {
            self.river.way
        };
        steps(seconds).max(1)
    }

    fn run_river(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let rolling = matches!(self.phase, Phase::Rolling | Phase::Closing);
        if self.phase == Phase::Rolling {
            let warn_at = self
                .river
                .change_at
                .saturating_sub(steps(tuning.river.warning));
            if self.tick == warn_at && self.river.next_way != self.river.way {
                let toward_camera = self.river.next_way > 0.0;
                events.push(Event::SwapComing { toward_camera });
            }
            if self.tick >= self.river.change_at {
                self.river.way = self.river.next_way;
                self.river.change_at = self.tick + self.until_change(tuning);
            }
        }
        let late = self.late(tuning);
        let river = &tuning.river;
        self.river.speed = if rolling {
            self.river.way * (river.slow + (river.fast - river.slow) * late)
        } else {
            0.0
        };
        self.river.run += self.river.speed * DT;

        // The river takes hold of the log, and holds it back past a speed.
        let spin = self.spin();
        let limit = river.top_spin * (0.6 + 0.4 * late);
        let over = (spin.abs() - limit).max(0.0) * spin.signum();
        let change =
            ((self.river.speed - spin) * river.pull * DT).clamp(-2.0, 2.0) - over * 4.0 * DT;
        let inertia = 0.5 * self.physics.mass(LOG).unwrap_or(0.0) * LOG_RADIUS * LOG_RADIUS;
        self.physics
            .twist(LOG, vec3(-change / LOG_RADIUS * inertia, 0.0, 0.0));
    }

    fn walk(&mut self, tuning: &Tuning, inputs: &[Input]) {
        let late = self.late(tuning);
        let feet = &tuning.feet;
        let grip = feet.grip + (feet.grip_late - feet.grip) * late;
        for seat in 0..SEATS {
            let id = roller_id(seat);
            let Some(body) = self.physics.body(id) else {
                continue;
            };
            let (y, vy) = (body.pos.y, body.vel.y);
            let person = inputs.get(seat).filter(|input| !input.away);
            let keys = match person {
                Some(input) => (input.axis_x() as i8, input.axis_y() as i8),
                None => {
                    let bot = &mut self.bots[seat];
                    bot.think(self.tick, seat, (y, vy), &tuning.bots, &mut self.rng);
                    (0, bot.key)
                }
            };
            let roller = &mut self.rollers[seat];
            // Nobody moves before the drum has finished.
            roller.keys = if self.phase == Phase::Ready {
                (0, 0)
            } else {
                keys
            };
            if roller.standing != Standing::Up {
                continue;
            }
            let Some(foot) = feet::footing(&self.physics, id, LOG, AXLE) else {
                continue;
            };
            roller.level = foot.normal.z;
            let (along, across) = (f32::from(roller.keys.0), f32::from(roller.keys.1));
            // Feet keep up with the bark by themselves, all of it while the
            // player runs and a part of it while they stand.
            let keep_up = if across == 0.0 { feet.idle } else { 1.0 };
            let stride = Stride {
                along: along * feet.along,
                across: (across * feet.walk - keep_up * foot.bark)
                    .clamp(-feet.top_run, feet.top_run),
                grip,
                share: feet.share,
            };
            let went = feet::stride(&mut self.physics, id, LOG, &foot, stride, GRAVITY);
            if went.abs() > 8.0 {
                roller.faces_camera = went > 0.0;
            }
        }
    }

    /// Who lost their footing, and who is in the water.
    fn fall_in(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let mut wet = Vec::new();
        for seat in 0..SEATS {
            let id = roller_id(seat);
            let Some(body) = self.physics.body(id) else {
                continue;
            };
            let pos = body.pos;
            self.rollers[seat].pos = pos;
            let footing = feet::footing(&self.physics, id, LOG, AXLE);
            let steep = footing.is_some_and(|foot| foot.normal.z < tuning.feet.slip_slope);
            // Off the log's end there is nothing under them at all.
            let low = pos.z < LOG_RADIUS * 0.6 + HEIGHT / 2.0;
            if self.rollers[seat].standing == Standing::Up && (steep || low) {
                self.rollers[seat].standing = Standing::Slipping;
                self.physics.set_upright(id, false);
                events.push(Event::Slipped { seat });
            }
            if pos.z < WATER {
                wet.push(seat);
            }
        }
        // Those who go in on the same step share a place.
        let place = (self.dry() - wet.len()) as u32 + 1;
        for seat in wet {
            self.physics.remove(roller_id(seat));
            self.rollers[seat].standing = Standing::Wet {
                since: self.tick,
                place,
            };
            events.push(Event::Splashed { seat, place });
        }
    }

    fn finish(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.phase == Phase::Rolling && self.dry() <= 1 {
            self.enter(Phase::Closing);
        }
        let heat = steps(tuning.fall.dead_heat);
        if self.phase != Phase::Closing || (self.dry() == 1 && self.phase_tick < heat) {
            return;
        }
        // The last one dry; or, with nobody dry, all who went in within a dead
        // heat of the last splash.
        let since = |roller: &Roller| match roller.standing {
            Standing::Wet { since, .. } => since,
            _ => u32::MAX,
        };
        let last = self.rollers.iter().map(since).max().unwrap_or(0);
        self.winners = (0..SEATS)
            .filter(|&seat| match since(&self.rollers[seat]) {
                u32::MAX => true,
                at => last != u32::MAX && at + heat >= last,
            })
            .collect();
        for &seat in &self.winners {
            self.wins[seat] += 1;
            if let Standing::Wet { place, .. } = &mut self.rollers[seat].standing {
                *place = 1;
            }
        }
        events.push(Event::Won {
            seats: self.winners.clone(),
        });
        self.enter(Phase::Over);
    }

    pub fn check(&self) -> Result<(), String> {
        let Some(log) = self.physics.body(LOG) else {
            return Err("the log is gone".to_string());
        };
        if (log.pos - AXLE).length() > 1.0 {
            return Err(format!("the log is at {:?}, off its axle", log.pos));
        }
        let lists = [
            self.rollers.len(),
            self.bots.len(),
            self.wins.len(),
            self.bodies.len(),
        ];
        if lists != [SEATS; 4] {
            return Err("a list by seat is not as long as the seats".to_string());
        }
        for (seat, roller) in self.rollers.iter().enumerate() {
            let body = self.physics.body(roller_id(seat));
            if roller.is_dry() != body.is_some() {
                return Err(format!(
                    "player {seat} is {:?} and has body {body:?}",
                    roller.standing
                ));
            }
            if body.is_some_and(|body| body.upright != (roller.standing == Standing::Up)) {
                return Err(format!(
                    "player {seat} is {:?} and held the other way",
                    roller.standing
                ));
            }
        }
        if self.phase == Phase::Over && self.winners.is_empty() {
            return Err("a fall is over and nobody won it".to_string());
        }
        Ok(())
    }
}
