//! Canal poles: a race over a canal planted with tall poles. Jump onto one and
//! your weight tips it; climb while it goes, and leap to the next before it
//! drops you in. A pole that was used is down for good.
//!
//! The canal runs from the near bank, x = 0, to the far one, x = `FAR`. The
//! camera looks across it, so the race goes to the right.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Doing, POLE, Stance, along, ring, tipped};
use crate::fx;
use crate::hud::{self, Words};
use crate::look::{COOL, CORNERS, LIGHT, WARM};
use crate::party::{Event, Keys, Party, Phase, Play};
use crate::scenery::{BANK_FROM, BANK_TO, DECK, MILL, POLDER};
use crate::walker::turned;
use crate::{SEATS, Tuning, steps};

/// Where the far bank begins, and half as wide as the canal is played on.
pub const FAR: f32 = 1120.0;
pub const HALF: f32 = 105.0;
/// The water, under banks at 0.
const WATER: f32 = -10.0;
/// How near to a pole hands take hold of it.
const GRAB: f32 = 13.0;
/// A pole leaning more than this is no longer held on to, or taken hold of.
const DOWN: f32 = 1.4;
const TOO_LOW: f32 = 0.85;
/// Where the two mills stand.
const MILLS: [f32; 2] = [240.0, 850.0];
const MILL_Y: f32 = -332.0;
const FOAM: [&str; 3] = ["foam_0", "foam_1", "foam_2"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanalPolesTuning {
    pub run: f32,
    pub swim: f32,
    pub climb: f32,
    pub topple: f32,
    pub lean: f32,
    pub leap: f32,
    pub rise: f32,
    pub gravity: f32,
    pub apart: f32,
    pub after_first: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Going {
    Running,
    Flying,
    /// On a pole, by its number.
    Climbing {
        pole: usize,
    },
    Swimming {
        since: u32,
    },
    Home {
        place: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vaulter {
    /// Between the feet, or in the water.
    pub pos: Vec3,
    pub vel: Vec3,
    pub going: Going,
    /// How far up the pole they are.
    pub high: f32,
    /// The pole they left last, which their hands do not take again.
    pub left: Option<usize>,
    pub heading: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pole {
    pub foot: Vec2,
    pub long: f32,
    /// How it leans, and how fast that grows: ways along the water, as long as
    /// the angle.
    pub tip: Vec2,
    pub tipping: Vec2,
    /// Somebody has been on it, so it is on its way down.
    pub loose: bool,
}

impl Pole {
    fn at(&self, high: f32) -> Vec3 {
        along(self.foot.at_height(WATER), self.tip, high)
    }

    pub fn stands(&self) -> bool {
        self.tip.length() < TOO_LOW
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CanalPoles {
    pub party: Party,
    pub vaulters: Vec<Vaulter>,
    pub poles: Vec<Pole>,
    /// The tick the first was home.
    pub first: Option<u32>,
    pub eye: f32,
}

impl CanalPoles {
    pub fn new(seed: u64, tuning: &Tuning) -> CanalPoles {
        let mut round = CanalPoles {
            party: Party::new(seed),
            vaulters: Vec::new(),
            poles: Vec::new(),
            first: None,
            eye: 0.0,
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    /// How far a leap from `pos` carries before it is `low` over the water.
    fn reach(tuning: &Tuning, pos: Vec3, low: f32) -> f32 {
        let rules = &tuning.canal_poles;
        let drop = pos.z - (WATER + low);
        let root = rules.rise * rules.rise + 2.0 * rules.gravity * drop;
        if root <= 0.0 {
            return 0.0;
        }
        rules.leap * (rules.rise + root.sqrt()) / rules.gravity
    }

    /// The standing pole a leap the way `way` would be meant for: the nearest
    /// to that way, not too far off.
    pub fn meant(&self, seat: usize, way: Vec2) -> Option<usize> {
        let me = &self.vaulters[seat];
        let on = match me.going {
            Going::Climbing { pole } => Some(pole),
            _ => me.left,
        };
        let from = me.pos.ground();
        let mut best = None;
        for (id, pole) in self.poles.iter().enumerate() {
            let off = pole.foot - from;
            let far = off.length();
            if Some(id) == on || !pole.stands() || !(12.0..150.0).contains(&far) {
                continue;
            }
            // Cosine of the angle between: within some 35 degrees.
            let straight = off.dot(way) / far;
            if straight < 0.8 {
                continue;
            }
            let cost = far + (1.0 - straight) * 260.0;
            if best.is_none_or(|(_, least)| cost < least) {
                best = Some((id, cost));
            }
        }
        best.map(|(id, _)| id)
    }

    /// Whether a leap now would bring `seat` to `pole` with height to spare.
    pub fn can_reach(&self, tuning: &Tuning, seat: usize, pole: usize) -> bool {
        let pos = self.vaulters[seat].pos;
        let far = self.poles[pole].foot.distance(pos.ground()) - GRAB * 0.6;
        Self::reach(tuning, pos, 12.0) >= far
    }

    fn leap(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.canal_poles;
        let keys = self.party.keys[seat];
        let mut way = keys.way();
        if let Going::Climbing { pole } = self.vaulters[seat].going {
            if way == Vec2::ZERO {
                way = self.poles[pole].tip.normalized();
            }
            self.vaulters[seat].left = Some(pole);
        }
        if way == Vec2::ZERO {
            way = vec2(1.0, 0.0);
        }
        if let Some(pole) = self.meant(seat, way) {
            way = (self.poles[pole].foot - self.vaulters[seat].pos.ground()).normalized();
        }
        let me = &mut self.vaulters[seat];
        me.vel = (way * rules.leap).at_height(rules.rise);
        me.going = Going::Flying;
        events.push(Event::Jumped { seat });
    }

    fn topple(&mut self, tuning: &Tuning) {
        let rules = &tuning.canal_poles;
        for (id, pole) in self.poles.iter_mut().enumerate() {
            if !pole.loose || pole.tip.length() >= DOWN {
                continue;
            }
            let mut push = Vec2::ZERO;
            for (seat, vaulter) in self.vaulters.iter().enumerate() {
                if vaulter.going == (Going::Climbing { pole: id }) {
                    push += self.party.keys[seat].way() * rules.lean;
                }
            }
            pole.tipping += (pole.tip * rules.topple + push) * DT;
            pole.tip += pole.tipping * DT;
            if pole.tip.length() >= DOWN {
                pole.tip = pole.tip.normalized() * 1.52;
                pole.tipping = Vec2::ZERO;
            }
        }
    }

    fn goes(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.canal_poles;
        let keys = self.party.keys[seat];
        let pressed = self.party.pressed[seat];
        let tick = self.party.tick;
        let way = keys.way();
        match self.vaulters[seat].going {
            Going::Running => {
                let me = &mut self.vaulters[seat];
                me.vel = me.vel + (way * rules.run - me.vel.ground()).at_height(0.0) * (10.0 * DT);
                me.pos = me.pos + me.vel * DT;
                if way != Vec2::ZERO {
                    me.heading = turned(me.heading, way.angle(), 12.0 * DT);
                }
                me.pos.x = me.pos.x.max(-88.0);
                me.pos.y = me.pos.y.clamp(-HALF, HALF);
                if pressed.a {
                    self.leap(tuning, seat, events);
                } else if self.vaulters[seat].pos.x > 0.0 {
                    self.vaulters[seat].going = Going::Flying;
                }
            }
            Going::Flying => {
                let me = &mut self.vaulters[seat];
                me.vel.z -= rules.gravity * DT;
                me.pos = me.pos + me.vel * DT;
                me.pos.x = me.pos.x.max(-88.0);
                me.pos.y = me.pos.y.clamp(-HALF, HALF);
                me.heading = turned(me.heading, me.vel.ground().angle(), 12.0 * DT);
                if me.pos.x < 0.0 && me.pos.z <= 0.0 && me.vel.z < 0.0 {
                    // Back on the near bank.
                    me.pos.z = 0.0;
                    me.vel.z = 0.0;
                    me.going = Going::Running;
                    me.left = None;
                } else if me.pos.x >= FAR && me.pos.z <= 0.0 {
                    self.comes_home(seat, events);
                } else if me.pos.z < WATER {
                    me.pos.z = WATER;
                    me.vel = Vec3::ZERO;
                    me.left = None;
                    me.going = Going::Swimming { since: tick };
                    events.push(Event::Splashed { seat });
                } else {
                    self.take_hold(seat, events);
                }
            }
            Going::Climbing { pole } => {
                let me = &mut self.vaulters[seat];
                let shaft = &self.poles[pole];
                me.high = (me.high + rules.climb * DT).min(shaft.long - 14.0);
                me.pos = shaft.at(me.high);
                let face = if way == Vec2::ZERO { shaft.tip } else { way };
                me.heading = turned(me.heading, face.angle(), 10.0 * DT);
                if pressed.a {
                    self.leap(tuning, seat, events);
                } else if me.pos.z < WATER + 6.0 && shaft.tip.length() > 1.0 {
                    me.left = Some(pole);
                    me.vel = Vec3::ZERO;
                    me.going = Going::Flying;
                }
            }
            Going::Swimming { since } => {
                let me = &mut self.vaulters[seat];
                me.pos = me.pos + (way * rules.swim * DT).at_height(0.0);
                me.pos.x = me.pos.x.max(3.0);
                me.pos.y = me.pos.y.clamp(-HALF, HALF);
                if way != Vec2::ZERO {
                    me.heading = turned(me.heading, way.angle(), 6.0 * DT);
                }
                if me.pos.x >= FAR {
                    self.comes_home(seat, events);
                } else if tick > since + steps(0.7) {
                    self.take_hold(seat, events);
                }
            }
            Going::Home { .. } => {
                // Up the bank, to watch.
                let me = &mut self.vaulters[seat];
                me.pos.z = 0.0;
                if me.pos.x < FAR + 34.0 {
                    me.pos.x += 40.0 * DT;
                    me.heading = 0.0;
                } else {
                    me.heading = turned(me.heading, std::f32::consts::FRAC_PI_2, 8.0 * DT);
                }
            }
        }
    }

    fn comes_home(&mut self, seat: usize, events: &mut Vec<Event>) {
        let place = self.party.finish(seat, events);
        let tick = self.party.tick;
        self.first.get_or_insert(tick);
        let me = &mut self.vaulters[seat];
        me.pos = vec3(me.pos.x.max(FAR), me.pos.y, 0.0);
        me.vel = Vec3::ZERO;
        me.going = Going::Home { place };
    }

    /// Takes the pole in reach, if there is one.
    fn take_hold(&mut self, seat: usize, events: &mut Vec<Event>) {
        let me = &self.vaulters[seat];
        let mut best = None;
        for (id, pole) in self.poles.iter().enumerate() {
            if Some(id) == me.left || !pole.stands() {
                continue;
            }
            let high = (me.pos.z - WATER) / trig::cos(pole.tip.length()).max(0.3);
            if high > pole.long - 6.0 {
                continue;
            }
            let gap = pole.at(high).ground().distance(me.pos.ground());
            if gap < GRAB && best.is_none_or(|(_, least, _)| gap < least) {
                best = Some((id, gap, high));
            }
        }
        let Some((id, _, high)) = best else {
            return;
        };
        let me = &mut self.vaulters[seat];
        let pole = &mut self.poles[id];
        // It tips the way they came, or ahead for one who climbs out.
        let mut came = me.vel.ground();
        if came.length() < 20.0 {
            came = vec2(40.0, 0.0);
        }
        pole.tipping += came.normalized() * if pole.loose { 0.2 } else { 0.42 };
        pole.loose = true;
        me.high = high.max(4.0);
        me.vel = Vec3::ZERO;
        me.going = Going::Climbing { pole: id };
        events.push(Event::Caught { seat });
    }

    pub fn camera(&self) -> Camera3 {
        Camera3::look(
            vec3(self.eye + 34.0, 236.0, 150.0),
            vec3(self.eye + 44.0, 0.0, 22.0),
        )
    }
}

impl Play for CanalPoles {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, tuning: &Tuning) {
        let rng = &mut self.party.rng;
        self.poles.clear();
        let mut x = 36.0;
        let mut row = 0;
        while x < FAR - 40.0 {
            // Fewer to choose from, the farther on.
            let many = if row < 5 { 6 } else { 5 };
            for spot in 0..many {
                let y = ((spot as f32 + 0.5) / many as f32 - 0.5) * 2.0 * (HALF - 6.0);
                let foot = vec2(x + rng.range_f32(-12.0, 12.0), y + rng.range_f32(-7.0, 7.0));
                self.poles.push(Pole {
                    foot,
                    long: rng.range_f32(104.0, 128.0),
                    tip: Vec2::ZERO,
                    tipping: Vec2::ZERO,
                    loose: false,
                });
            }
            x += tuning.canal_poles.apart * rng.range_f32(0.94, 1.06);
            row += 1;
        }
        self.vaulters.clear();
        for seat in 0..SEATS {
            let spot = (seat * 3 + self.party.go as usize + 2) % SEATS;
            self.vaulters.push(Vaulter {
                pos: vec3(-46.0, (spot as f32 - 3.5) * 25.0, 0.0),
                vel: Vec3::ZERO,
                going: Going::Running,
                high: 0.0,
                left: None,
                heading: 0.0,
            });
        }
        self.first = None;
        self.eye = 40.0;
    }

    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys {
        let me = self.vaulters[seat].clone();
        let mut keys = self.party.keys[seat];
        keys.a = false;
        let nearest = |to: Vec2, ahead: f32| {
            (self.poles.iter().enumerate())
                .filter(|(_, pole)| pole.stands() && !pole.loose && pole.foot.x > to.x + ahead)
                .min_by(|(_, a), (_, b)| {
                    let far = |pole: &Pole| pole.foot.distance(to);
                    far(a).total_cmp(&far(b))
                })
                .map(|(id, _)| id)
        };
        match me.going {
            Going::Running => {
                let aim = nearest(me.pos.ground(), 0.0);
                let to = aim.map_or(vec2(60.0, me.pos.y), |id| self.poles[id].foot);
                if self.party.looks(seat, 0.08, 0.3) {
                    let off = to - me.pos.ground();
                    keys = Keys::toward(vec2(off.x.min(60.0), off.y));
                }
                let edge = self.party.between(seat, -6.0, -16.0);
                keys.a = me.pos.x > edge;
                keys
            }
            Going::Climbing { pole } => {
                // How early or late this bot leaps, made up once a pole.
                if self.party.minds[seat].mark.x != pole as f32 + 1.0 {
                    let off = self.party.between(seat, 6.0, 30.0);
                    let mood = self.party.rng.range_f32(-off, off);
                    self.party.minds[seat].mark = vec2(pole as f32 + 1.0, mood);
                }
                let slip = self.party.minds[seat].mark.y;
                let from = me.pos.ground();
                let aim = (self.poles.iter().enumerate())
                    .filter(|&(id, other)| {
                        let ahead = other.foot.x - self.poles[pole].foot.x;
                        id != pole && !other.loose && (40.0..150.0).contains(&ahead)
                    })
                    .min_by(|(_, a), (_, b)| {
                        let far = |pole: &Pole| pole.foot.distance(from);
                        far(a).total_cmp(&far(b))
                    })
                    .map(|(_, other)| other.foot);
                let to = aim.unwrap_or(vec2(FAR + 20.0, me.pos.y));
                let off = to - from;
                if self.party.looks(seat, 0.05, 0.2) {
                    keys = Keys::toward(off);
                    if off.x < 0.0 && aim.is_none() {
                        keys.right = true;
                    }
                }
                let ready = Self::reach(tuning, me.pos, 14.0) >= off.length() - 6.0 + slip;
                keys.a = ready || self.poles[pole].tip.length() > 1.15;
                keys
            }
            Going::Swimming { .. } => {
                if self.party.looks(seat, 0.1, 0.4) {
                    let to = nearest(me.pos.ground(), -20.0)
                        .map(|id| self.poles[id].foot)
                        .filter(|foot| foot.distance(me.pos.ground()) < 130.0)
                        .unwrap_or(vec2(FAR + 40.0, me.pos.y));
                    keys = Keys::toward(to - me.pos.ground());
                }
                keys
            }
            Going::Flying | Going::Home { .. } => keys,
        }
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.party.phase != Phase::Ready {
            self.topple(tuning);
            for seat in 0..SEATS {
                self.goes(tuning, seat, events);
            }
            let wait = steps(tuning.canal_poles.after_first);
            let all = (0..SEATS).all(|seat| !self.is_in(seat));
            if let Some(first) = self.first
                && self.party.playing()
                && (all || self.party.tick >= first + wait)
            {
                let home = |vaulter: &Vaulter| vaulter.going == (Going::Home { place: 1 });
                let winner = self.vaulters.iter().position(home);
                self.party.win(winner.into_iter().collect(), events);
            }
        }
        let front = (0..SEATS)
            .map(|seat| self.vaulters[seat].pos.x)
            .fold(0.0, f32::max);
        let to = if self.is_in(0) && self.party.phase != Phase::Over {
            self.vaulters[0].pos.x
        } else {
            front.min(FAR)
        };
        self.eye += (to.clamp(40.0, FAR - 60.0) - self.eye) * 0.07;
    }

    fn stance(&self, _tuning: &Tuning, seat: usize) -> Stance {
        let me = &self.vaulters[seat];
        let tick = self.party.tick;
        let mut stance = Stance::new(seat, me.pos, me.heading);
        stance.beat = tick;
        match me.going {
            Going::Running => {}
            // Up the bank with their arms in the air, and then they jump there.
            Going::Home { .. } if me.pos.x < FAR + 34.0 => stance.arms = Arms::Up,
            Going::Home { .. } => stance.cheer(tick),
            Going::Flying => {
                stance.doing = Doing::Flies;
                stance.arms = Arms::Up;
            }
            Going::Climbing { pole } => {
                // Behind the pole, holding on, and leaning as it does.
                stance.tilt = tipped(self.poles[pole].tip);
                let turn = stance.tilt * Turn3::about_z(me.heading);
                stance.feet = me.pos + turn.apply(vec3(-POLE, 0.0, -8.0));
                stance.doing = Doing::Climbs {
                    high: me.high,
                    kicks: false,
                };
            }
            Going::Swimming { .. } => {
                let bob = trig::sin(tick as f32 * 0.1 + seat as f32) * 1.0;
                stance.feet = me.pos + vec3(0.0, 0.0, -13.0 + bob);
                stance.doing = Doing::Swims;
            }
        }
        stance
    }

    fn is_in(&self, seat: usize) -> bool {
        !matches!(self.vaulters[seat].going, Going::Home { .. })
    }

    fn check(&self) -> Result<(), String> {
        for (seat, me) in self.vaulters.iter().enumerate() {
            let Vec3 { x, y, z } = me.pos;
            let inside = (-90.0..FAR + 60.0).contains(&x) && y.abs() <= HALF + 130.0;
            if !inside || !(WATER - 1.0..240.0).contains(&z) {
                return Err(format!("player {seat} is at {x}, {y}, {z}"));
            }
            if let Going::Climbing { pole } = me.going
                && !self.poles[pole].loose
            {
                return Err(format!("player {seat} is on a pole that does not know it"));
            }
        }
        Ok(())
    }

    fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        let camera = self.camera();
        d.clear(HORIZON);
        d.scene(camera)
            .light(LIGHT)
            .shadows(330.0)
            .soft()
            .baked(CORNERS)
            .tint(WARM, COOL)
            .haze(HORIZON.with_alpha(140), 480.0, 1300.0)
            .sky(SKY, HORIZON);
        self.draw_canal(d);
        // The pole a leap would be for, bright once it is in reach.
        let climbing = matches!(self.vaulters[0].going, Going::Climbing { .. });
        let way = match self.vaulters[0].going {
            Going::Climbing { pole } if self.party.keys[0].way() == Vec2::ZERO => {
                self.poles[pole].tip.normalized()
            }
            _ => self.party.keys[0].way(),
        };
        let meant = (climbing && self.party.playing())
            .then(|| self.meant(0, way))
            .flatten();
        for (id, pole) in self.poles.iter().enumerate() {
            self.draw_pole(id, pole, meant == Some(id), tuning, d);
        }
        for seat in 0..SEATS {
            self.draw_vaulter(seat, tuning, d);
        }
        if self.party.phase == Phase::Over {
            let at = vec3(self.eye + 60.0, 0.0, 30.0);
            fx::confetti(d, self.party.phase_tick, at, 150.0);
        }
        d.end_scene();
        let me = &self.vaulters[0];
        let ahead = (self.vaulters.iter())
            .filter(|other| other.pos.x > me.pos.x)
            .count() as u32;
        let place = match me.going {
            Going::Home { place } => place,
            _ => ahead + 1,
        };
        let words = Words {
            go: "GO!",
            how: "LEAP WHEN THE NEXT POLE TURNS BRIGHT",
            keys: match me.going {
                Going::Swimming { .. } => "SWIM TO A POLE THAT STILL STANDS",
                _ => "LEAN TO AIM   {a}: LEAP",
            },
            line: Some(hud::ordinal(place)),
            won: None,
            you: Some(me.pos + vec3(0.0, 0.0, 26.0)),
            out: Some(format!("HOME, {}", hud::ordinal(place))),
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x5fa8ea);
const HORIZON: Color = Color::hex(0xdceef2);

impl CanalPoles {
    /// Whether something at `x`, `wide` to each side, may be in the picture.
    fn near(&self, x: f32, wide: f32) -> bool {
        (x - self.eye).abs() < 480.0 + wide
    }

    fn draw_canal(&self, d: &mut DrawList) {
        let tick = self.party.tick as f32;
        let bob = |own: f32| trig::sin(tick * 0.04 + own);
        // The water goes by slowly, and meets itself again every 160 units.
        let run = (tick * 0.05).rem_euclid(160.0);
        for strip in -2..9i32 {
            let x = strip as f32 * 160.0 + run;
            if self.near(x + 80.0, 90.0) {
                d.solid("canal", vec3(x, 0.0, WATER - 0.5))
                    .tag("canal", strip.unsigned_abs());
            }
        }
        for lick in 0..64u32 {
            let x = (lick * 83 % 64) as f32 / 64.0 * FAR;
            let y = (lick * 47 % 61) as f32 / 61.0 * 420.0 - 250.0;
            if self.near(x, 0.0) {
                d.solid(
                    FOAM[lick as usize % 3],
                    vec3(x + bob(lick as f32) * 6.0, y, WATER),
                )
                .turn(1.57)
                .scale(0.7 + 0.2 * bob(lick as f32 * 2.0))
                .no_shadow()
                .tag("streak", lick);
            }
        }
        self.draw_banks(d);
        // Lilies by the far bank, and a family of ducks that swims along it.
        for lily in 0..12u32 {
            let x = 40.0 + lily as f32 * 94.0;
            let y = -228.0 + (lily * 29 % 40) as f32;
            if self.near(x, 10.0) {
                d.solid("lily", vec3(x + bob(lily as f32), y, WATER + 0.3))
                    .turn(lily as f32)
                    .no_shadow()
                    .tag("lily", lily);
            }
        }
        let swim = (tick * 0.12).rem_euclid(FAR + 300.0) - 100.0;
        for duck in 0..4u32 {
            let x = swim - duck as f32 * if duck == 0 { 0.0 } else { 14.0 };
            if self.near(x, 10.0) && (20.0..FAR - 20.0).contains(&x) {
                let y = -182.0 + trig::sin(x * 0.02) * 12.0;
                let high = WATER + bob(duck as f32) * 0.4;
                d.solid("duck", vec3(x, y, high))
                    .turn(trig::cos(x * 0.02) * 0.24)
                    .scale(if duck == 0 { 1.2 } else { 0.7 })
                    .tag("duck", duck);
            }
        }
        // Those who watch, across the canal and where the race ends.
        let across = (0..36u32).map(|one| {
            let row = (one % 2) as f32;
            vec3(60.0 + one as f32 * 28.0, -286.0 - row * 12.0, 0.0)
        });
        let home = (0..12u32).map(|one| {
            vec3(
                FAR + 70.0 + (one % 2) as f32 * 14.0,
                one as f32 * 19.0 - 130.0,
                0.0,
            )
        });
        let fans = across
            .map(|at| (at, 1.57))
            .chain(home.map(|at| (at, 2.9)))
            .filter(|(at, _)| self.near(at.x, 0.0));
        fx::crowd(d, self.party.tick, self.party.phase == Phase::Over, fans);
        // The mills' sails.
        for (id, x) in MILLS.into_iter().enumerate() {
            if self.near(x, 90.0) {
                d.solid("mill_sails", vec3(x, MILL_Y + 22.0, 92.0))
                    .orient(Turn3::about(vec3(0.0, 1.0, 0.0), tick * 0.008 + id as f32))
                    .no_shadow()
                    .tag("mill", id as u32);
            }
        }
    }

    /// What stands still.
    fn draw_banks(&self, d: &mut DrawList) {
        for (at, names) in [(0.0, &BANK_FROM[..]), (FAR, &BANK_TO[..])] {
            if self.near(at, 200.0) {
                for (id, &name) in names.iter().enumerate() {
                    d.solid(name, vec3(at, 0.0, 0.0))
                        .no_shadow()
                        .tag("bank", id as u32);
                }
            }
        }
        if self.near(-30.0, 40.0) {
            for name in DECK {
                d.solid(name, Vec3::ZERO).no_shadow().tag("boards", 0);
            }
        }
        if self.near(FAR + 40.0, 40.0) {
            d.solid("landing", vec3(FAR + 42.0, 0.0, 0.1))
                .no_shadow()
                .tag("sand", 0);
        }
        // The land behind the canal, in pieces that fit each other.
        for part in -3..9 {
            let x = part as f32 * 200.0;
            if self.near(x + 100.0, 260.0) {
                for (id, name) in POLDER.into_iter().enumerate() {
                    d.solid(name, vec3(x, 0.0, 0.0))
                        .no_shadow()
                        .tag("land", id as u32);
                }
            }
        }
        let mut stands = |name: &'static str, at: Vec3, turn: f32, scale: f32, id: u32| {
            if self.near(at.x, 110.0) {
                d.solid(name, at)
                    .turn(turn)
                    .scale(scale)
                    .no_shadow()
                    .tag("behind", id);
            }
        };
        for tree in 0..34u32 {
            let x = tree as f32 * 52.0 - 300.0 + (tree * 31 % 17) as f32;
            let size = 0.95 + (tree * 29 % 10) as f32 * 0.04;
            stands(
                "poplar",
                vec3(x, -470.0 - (tree * 53 % 40) as f32, 0.0),
                tree as f32,
                size,
                tree,
            );
        }
        for (id, x) in [-190.0, 520.0, 1010.0].into_iter().enumerate() {
            stands("farm", vec3(x, -390.0, 0.0), 0.0, 1.0, 100 + id as u32);
        }
        for (id, x) in [70.0, 640.0, 1180.0].into_iter().enumerate() {
            stands(
                "willow",
                vec3(x, -318.0, 0.0),
                id as f32,
                1.0,
                110 + id as u32,
            );
        }
        for cow in 0..14u32 {
            let x = -120.0 + cow as f32 * 96.0 + (cow * 37 % 50) as f32;
            let name = if cow % 2 == 0 { "cow_a" } else { "cow_b" };
            stands(
                name,
                vec3(x, -340.0 - (cow * 41 % 60) as f32, 0.0),
                cow as f32 * 2.3,
                1.15,
                120 + cow,
            );
        }
        for part in 0..16u32 {
            stands(
                "fence",
                vec3(-200.0 + part as f32 * 84.0, -306.0, 0.0),
                0.0,
                1.0,
                140 + part,
            );
        }
        for (id, x) in MILLS.into_iter().enumerate() {
            for name in MILL {
                stands(name, vec3(x, MILL_Y, 0.0), 0.0, 1.0, 160 + id as u32);
            }
        }
        for reed in 0..40u32 {
            let x = 14.0 + reed as f32 * 28.0 + (reed * 17 % 13) as f32;
            let name = if reed % 2 == 0 { "reeds_a" } else { "reeds_b" };
            if reed * 7 % 5 != 0 {
                stands(name, vec3(x, -258.0, WATER + 2.0), 0.0, 1.0, 200 + reed);
            }
        }
        for tuft in 0..70u32 {
            let side = tuft % 2 == 0;
            let away = 70.0 + (tuft * 43 % 130) as f32;
            let x = if side { -away } else { FAR + 30.0 + away };
            let y = (tuft * 61 % 53) as f32 / 53.0 * 330.0 - 190.0;
            let name = if tuft % 5 == 0 { "clover" } else { "meadow" };
            stands(name, vec3(x, y, 0.0), tuft as f32, 1.0, 260 + tuft);
        }
    }

    fn draw_pole(&self, id: usize, pole: &Pole, meant: bool, tuning: &Tuning, d: &mut DrawList) {
        if !self.near(pole.foot.x, 0.0) {
            return;
        }
        // The bright ones are the next pole, and brighter once it is in reach.
        let (low, high) = if meant && self.can_reach(tuning, 0, id) {
            ("pole_now_low", "pole_now_high")
        } else if meant {
            ("pole_meant_low", "pole_meant_high")
        } else if pole.loose {
            ("pole_used_low", "pole_used_high")
        } else {
            ("pole_plain_low", "pole_plain_high")
        };
        let turn = tipped(pole.tip);
        for (name, at) in [(low, 0.0), (high, pole.long)] {
            d.solid(name, pole.at(at))
                .orient(turn)
                .tag("pole", id as u32);
        }
        d.solid("wake", pole.foot.at_height(WATER + 0.3))
            .scale(0.42 + 0.05 * trig::sin(self.party.tick as f32 * 0.07 + id as f32))
            .no_shadow()
            .tag("wake", id as u32);
    }

    fn draw_vaulter(&self, seat: usize, tuning: &Tuning, d: &mut DrawList) {
        let me = &self.vaulters[seat];
        let tick = self.party.tick;
        match me.going {
            Going::Running | Going::Home { .. } => {
                if seat == 0 {
                    ring(d, me.pos);
                }
                if me.going == Going::Running {
                    fx::trail(d, me.pos, me.vel.ground(), tick, seat as u32, "puff");
                }
            }
            Going::Flying | Going::Climbing { .. } => {}
            Going::Swimming { .. } => {
                if seat == 0 {
                    ring(d, me.pos);
                }
                fx::wake(d, me.pos.ground().at_height(WATER + 0.6), tick, seat as u32);
            }
        }
        self.party.bodies[seat].draw(d, &self.stance(tuning, seat));
    }
}
