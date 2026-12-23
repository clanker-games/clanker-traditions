//! Canal poles: a race over a canal planted with tall poles. Jump onto one and
//! your weight tips it; climb while it goes, and leap to the next before it
//! drops you in. A pole that was used is down for good.
//!
//! The canal runs from the near bank, x = 0, to the far one, x = `FAR`. The
//! camera looks across it, so the race goes to the right.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Figure, along, ring, stick, tipped};
use crate::hud::{self, Words};
use crate::party::{Event, Keys, Party, Phase, Play};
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
    pub legs: f32,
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
                me.legs += me.vel.ground().length() * DT;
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
                me.legs += rules.climb * DT;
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
                    me.legs += 40.0 * DT;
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
                legs: 0.0,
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
            .light(vec3(-0.45, 0.6, 1.1))
            .shadows(330.0)
            .soft()
            .tint(Color::rgba(255, 214, 150, 40), Color::rgba(56, 84, 170, 40))
            .haze(HORIZON.with_alpha(170), 480.0, 1300.0)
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
            self.draw_vaulter(seat, d);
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
            hint: match me.going {
                Going::Swimming { .. } => "SWIM TO A POLE THAT STILL STANDS".to_string(),
                _ => "ARROWS LEAN AND AIM   {a} LEAPS, ONCE THE NEXT POLE IS BRIGHT".to_string(),
            },
            line: Some(hud::ordinal(place)),
            won: None,
            you: Some(me.pos + vec3(0.0, 0.0, 26.0)),
            out: Some(format!("HOME, {}", hud::ordinal(place))),
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x7fb2e2);
const HORIZON: Color = Color::hex(0xe4ecec);
const CANAL: Color = Color::hex(0x3c7f8f);
const STREAK: Color = Color::hex(0x5b9fad);
const GRASS: Color = Color::hex(0x74a850);
const SAND: Color = Color::hex(0xe3cf98);
const PLANK: Color = Color::hex(0xb08560);
const WOOD: Color = Color::hex(0xc9a36b);
const WOOD_USED: Color = Color::hex(0x8d6f4c);
const MEANT: Color = Color::hex(0xf3e2b0);
const NOW: Color = Color::hex(0xffcf2e);
const BAND: Color = Color::hex(0xd8503c);
const BRICK: Color = Color::hex(0xa8573f);
const SAIL: Color = Color::hex(0xf0ead8);

impl CanalPoles {
    fn draw_canal(&self, d: &mut DrawList) {
        let middle = FAR / 2.0;
        d.block(
            vec3(middle, 0.0, WATER - 10.0),
            vec3(FAR + 40.0, 520.0, 20.0),
            CANAL,
        )
        .tag("canal", 0);
        for streak in 0..70u32 {
            let x = (streak * 83 % 70) as f32 / 70.0 * FAR;
            let y = (streak * 47 % 61) as f32 / 61.0 * 420.0 - 250.0;
            if (x - self.eye).abs() > 420.0 {
                continue;
            }
            let bob = trig::sin(self.party.tick as f32 * 0.03 + streak as f32) * 6.0;
            d.block(vec3(x + bob, y, WATER + 0.2), vec3(16.0, 2.2, 0.6), STREAK)
                .no_shadow()
                .tag("streak", streak);
        }
        for (side, from) in [(-1.0f32, 0.0), (1.0, FAR)] {
            d.block(
                vec3(from + side * 300.0, 0.0, -15.0),
                vec3(600.0, 900.0, 30.0),
                GRASS,
            )
            .tag("bank", 0);
        }
        // Boards to jump from, and the sand to land on.
        d.block(
            vec3(-30.0, 0.0, 0.1),
            vec3(62.0, HALF * 2.0 + 10.0, 1.0),
            PLANK,
        )
        .no_shadow()
        .tag("boards", 0);
        d.block(
            vec3(FAR + 40.0, 0.0, 0.1),
            vec3(82.0, HALF * 2.0 + 10.0, 1.0),
            SAND,
        )
        .no_shadow()
        .tag("sand", 0);
        // The land behind, with poplars and two mills.
        d.block(
            vec3(middle, -470.0, -14.0),
            vec3(FAR + 1300.0, 420.0, 28.0),
            GRASS,
        )
        .no_shadow()
        .tag("land", 0);
        for tree in 0..34u32 {
            let x = tree as f32 * 52.0 - 260.0 + (tree * 31 % 17) as f32;
            if (x - self.eye).abs() < 640.0 {
                d.solid("pine", vec3(x, -330.0 - (tree * 53 % 60) as f32, 0.0))
                    .scale(1.0 + (tree * 29 % 10) as f32 * 0.05)
                    .no_shadow()
                    .tag("tree", tree);
            }
        }
        for (id, x) in [180.0, 830.0].into_iter().enumerate() {
            let foot = vec3(x, -290.0, 0.0);
            let id = id as u32;
            for (high, wide) in [(20.0, 40.0), (56.0, 32.0), (86.0, 26.0)] {
                d.block(foot + vec3(0.0, 0.0, high), vec3(wide, wide, 36.0), BRICK)
                    .no_shadow()
                    .tag("mill", id);
            }
            let hub = foot + vec3(0.0, 16.0, 100.0);
            for sail in 0..4 {
                let turn =
                    self.party.tick as f32 * 0.008 + sail as f32 * std::f32::consts::FRAC_PI_2;
                let (sin, cos) = trig::sin_cos(turn);
                let end = hub + vec3(cos * 58.0, 2.0, sin * 58.0);
                d.block((hub + end) * 0.5, vec3(58.0, 2.0, 9.0), SAIL)
                    .orient(Turn3::about(vec3(0.0, 1.0, 0.0), -turn))
                    .no_shadow()
                    .tag("mill", id);
            }
        }
    }

    fn draw_pole(&self, id: usize, pole: &Pole, meant: bool, tuning: &Tuning, d: &mut DrawList) {
        if (pole.foot.x - self.eye).abs() > 420.0 {
            return;
        }
        let tag = ("pole", id as u32);
        let color = if meant && self.can_reach(tuning, 0, id) {
            NOW
        } else if meant {
            MEANT
        } else if pole.loose {
            WOOD_USED
        } else {
            WOOD
        };
        let thick = if meant { 5.0 } else { 3.6 };
        stick(d, pole.at(0.0), pole.at(pole.long), thick, color, tag);
        if pole.tip.length() < DOWN {
            let top = pole.long;
            stick(d, pole.at(top - 9.0), pole.at(top), 4.4, BAND, tag);
        }
        d.solid("ring", pole.foot.at_height(WATER))
            .scale(0.42)
            .no_shadow()
            .tag("wake", id as u32);
    }

    fn draw_vaulter(&self, seat: usize, d: &mut DrawList) {
        let me = &self.vaulters[seat];
        let mut figure = Figure::new(seat, me.pos, me.heading);
        figure.legs = me.legs;
        match me.going {
            Going::Running | Going::Home { .. } => {
                if seat == 0 {
                    ring(d, me.pos);
                }
                if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
                    figure.arms = Arms::Up;
                }
            }
            Going::Flying => figure.arms = Arms::Up,
            Going::Climbing { pole } => {
                let shaft = &self.poles[pole];
                // Behind the pole, holding on, and leaning as it does.
                figure.turn = tipped(shaft.tip) * Turn3::about_z(me.heading);
                figure.feet = me.pos + figure.turn.apply(vec3(-7.0, 0.0, -8.0));
                figure.arms = Arms::Ahead;
            }
            Going::Swimming { .. } => {
                let bob = trig::sin(self.party.tick as f32 * 0.1 + seat as f32) * 1.0;
                figure.feet = me.pos + vec3(0.0, 0.0, -13.0 + bob);
                figure.arms = Arms::Out;
                if seat == 0 {
                    ring(d, me.pos);
                }
            }
        }
        figure.draw(d);
    }
}
