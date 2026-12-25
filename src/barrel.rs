//! The barrel: everyone stands on the lid of one giant barrel that hangs from
//! a rope, with a club each. Knock out the planks under the others while the
//! whole thing swings. The last one standing wins.
//!
//! Places are on the lid, which leans: `on_lid` says where they are in the
//! picture.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Doing, FLAT, Ground, Stance, stick, tipped};
use crate::fx;
use crate::hud::{self, Words, ordinal};
use crate::look::{COLORS, COOL, CORNERS, LIGHT, WARM};
use crate::party::{Event, Keys, Party, Phase, Play};
use crate::scenery::{HOOPS, INSIDE, TOWN_0, TOWN_1, TOWN_2, TOWN_3, TOWN_4, TOWN_SQUARE};
use crate::walker::{RADIUS, Walker, part, two};
use crate::{SEATS, Tuning, steps};

/// The lid, and the planks it is made of.
pub const LID: f32 = 104.0;
const PLANK: Vec2 = vec2(26.0, 13.0);
const ACROSS: usize = 8;
const DEEP: usize = 16;
/// From the lid up to the hook, and down to the snow.
const ROPE: f32 = 190.0;
const DROP: f32 = 150.0;
/// How far ahead the arm with the club is raised when that is level.
const ARM_LOW: f32 = 1.15;
/// How long after it begins a blow lands.
const LANDS: f32 = 0.13;
/// What a plank can take, and how worn it is when it shows as split.
const WORN_OUT: u8 = 5;
const SPLIT_AT: u8 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BarrelTuning {
    pub run: f32,
    pub grip: f32,
    pub hop: f32,
    pub hop_rest: f32,
    pub blow_rest: f32,
    pub knock: f32,
    pub stun: f32,
    pub hangs: f32,
    pub settles: f32,
    pub load: f32,
    pub jolt: f32,
    pub slide: f32,
    pub rots_from: f32,
    pub rots: f32,
    pub rots_late: f32,
    pub time: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plank {
    /// Outside the lid.
    None,
    /// With how worn it is: at `WORN_OUT` it is gone.
    There(u8),
    /// Since a tick.
    Gone(u32),
}

impl Plank {
    fn is_there(self) -> bool {
        matches!(self, Plank::There(_))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Barrel {
    pub party: Party,
    pub players: Vec<Walker>,
    /// The tick each fell, and whether through the lid or off it.
    pub fell: Vec<Option<(u32, bool)>>,
    pub places: Vec<u32>,
    /// Ticks until a blow lands.
    pub blow: Vec<u32>,
    /// In rows from the far left.
    pub planks: Vec<Plank>,
    /// How the lid leans, and how fast that changes.
    pub tip: Vec2,
    pub tipping: Vec2,
    pub rots_at: u32,
}

fn middle_of(plank: usize) -> Vec2 {
    vec2(
        ((plank % ACROSS) as f32 + 0.5 - ACROSS as f32 / 2.0) * PLANK.x,
        ((plank / ACROSS) as f32 + 0.5 - DEEP as f32 / 2.0) * PLANK.y,
    )
}

impl Barrel {
    pub fn new(seed: u64, tuning: &Tuning) -> Barrel {
        let mut round = Barrel {
            party: Party::new(seed),
            players: Vec::new(),
            fell: Vec::new(),
            places: Vec::new(),
            blow: Vec::new(),
            planks: Vec::new(),
            tip: Vec2::ZERO,
            tipping: Vec2::ZERO,
            rots_at: 0,
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    pub fn camera() -> Camera3 {
        Camera3::look(vec3(0.0, 262.0, 268.0), vec3(0.0, 2.0, 4.0)).angle(0.66)
    }

    pub fn plank_at(pos: Vec2) -> Option<usize> {
        let x = (pos.x / PLANK.x + ACROSS as f32 / 2.0).floor();
        let y = (pos.y / PLANK.y + DEEP as f32 / 2.0).floor();
        let inside = (0.0..ACROSS as f32).contains(&x) && (0.0..DEEP as f32).contains(&y);
        inside.then(|| y as usize * ACROSS + x as usize)
    }

    pub fn holds(&self, pos: Vec2) -> bool {
        Self::plank_at(pos).is_some_and(|plank| self.planks[plank].is_there())
    }

    /// Where a place on the lid is in the scene, `up` over it.
    fn on_lid(&self, pos: Vec2, up: f32) -> Vec3 {
        let hook = vec3(0.0, 0.0, ROPE);
        hook + tipped(self.tip).apply(pos.at_height(up - ROPE))
    }

    /// Wears a plank by `wear`, until it gives.
    fn hit(&mut self, plank: usize, wear: u8, events: &mut Vec<Event>) {
        if let Plank::There(worn) = &mut self.planks[plank] {
            *worn += wear;
            if *worn >= WORN_OUT {
                self.planks[plank] = Plank::Gone(self.party.tick);
                events.push(Event::Cracked);
            }
        }
    }

    fn lands(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.barrel;
        let me = &self.players[seat];
        let (from, facing) = (me.pos, me.facing());
        events.push(Event::Struck { seat });
        let at = from + facing * 17.0;
        // The plank under the club takes it worst, and its neighbors a little.
        for (aside, wear) in [(0.0, 2), (PLANK.y, 1), (-PLANK.y, 1)] {
            if let Some(plank) = Self::plank_at(at + vec2(0.0, aside)) {
                self.hit(plank, wear, events);
            }
        }
        self.tipping += at * (rules.jolt / LID);
        for other in 0..SEATS {
            let them = &self.players[other];
            let off = them.pos - from;
            if other != seat
                && self.fell[other].is_none()
                && off.length() < 23.0
                && them.up < 12.0
                && off.normalized().dot(facing) > 0.55
            {
                self.players[other].knock(facing * rules.knock, steps(rules.stun));
                events.push(Event::Bumped { seat, other });
            }
        }
    }

    fn swing(&mut self, tuning: &Tuning) {
        let rules = &tuning.barrel;
        let mut load = Vec2::ZERO;
        for (seat, me) in self.players.iter().enumerate() {
            if self.fell[seat].is_none() && me.grounded() {
                load += me.pos * (rules.load / LID);
            }
        }
        let push = load + self.tip * -rules.hangs + self.tipping * -rules.settles;
        self.tipping += push * DT;
        self.tip += self.tipping * DT;
        let far = self.tip.length();
        if far > 0.3 {
            self.tip *= 0.3 / far;
            self.tipping *= 0.9;
        }
    }

    /// The lid goes by itself too, in the end: a plank at a time, sooner and
    /// sooner.
    fn rot(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let rules = &tuning.barrel;
        let ran = self.party.phase_tick as f32 * DT;
        if ran < rules.rots_from || self.party.tick < self.rots_at {
            return;
        }
        let late = ((ran - rules.rots_from) / (rules.time - rules.rots_from)).min(1.0);
        let wait = rules.rots + (rules.rots_late - rules.rots) * late;
        self.rots_at = self.party.tick + steps(wait).max(1);
        // The rim first, as a rule: of three, the one farthest out.
        let left: Vec<usize> = (0..self.planks.len())
            .filter(|&plank| self.planks[plank].is_there())
            .collect();
        if left.is_empty() {
            return;
        }
        let rng = &mut self.party.rng;
        let picks = [0; 3].map(|_| left[rng.index(left.len())]);
        let far = |plank: usize| middle_of(plank).length();
        let plank = (picks.into_iter())
            .max_by(|&a, &b| far(a).total_cmp(&far(b)))
            .unwrap_or(left[0]);
        self.hit(plank, 2, events);
    }

    fn safe(&self, pos: Vec2) -> f32 {
        // How bad it is to be at a place: a hole, a cracked plank, the edge.
        let mut bad = match Self::plank_at(pos).map(|plank| self.planks[plank]) {
            Some(Plank::There(worn)) if worn < SPLIT_AT => f32::from(worn) * 2.0,
            Some(Plank::There(_)) => 20.0,
            _ => 90.0,
        };
        bad += (pos.length() - LID * 0.72).max(0.0) * 0.6;
        bad
    }
}

impl Play for Barrel {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, _tuning: &Tuning) {
        self.planks = (0..ACROSS * DEEP)
            .map(|plank| {
                if middle_of(plank).length() < LID - 2.0 {
                    Plank::There(0)
                } else {
                    Plank::None
                }
            })
            .collect();
        self.players = (0..SEATS)
            .map(|seat| {
                let angle =
                    (seat as f32 + self.party.go as f32 * 3.0) * std::f32::consts::FRAC_PI_4 + 0.4;
                let way = Vec2::from_angle(angle.rem_euclid(std::f32::consts::TAU));
                Walker::at(way * 54.0, (-way).angle())
            })
            .collect();
        self.fell = vec![None; SEATS];
        self.places = vec![0; SEATS];
        self.blow = vec![0; SEATS];
        self.tip = Vec2::ZERO;
        self.tipping = Vec2::ZERO;
        self.rots_at = 0;
    }

    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys {
        let mut keys = self.party.keys[seat];
        (keys.a, keys.b) = (false, false);
        if !self.party.looks(seat, 0.07, 0.34) {
            return keys;
        }
        let me = self.players[seat].clone();
        let rival = (0..SEATS)
            .filter(|&other| other != seat && self.fell[other].is_none())
            .min_by(|&a, &b| {
                let far = |other: usize| self.players[other].pos.distance(me.pos);
                far(a).total_cmp(&far(b))
            });
        let Some(rival) = rival else {
            return Keys::default();
        };
        let them = &self.players[rival];
        let (to, soon) = (them.pos - me.pos, them.pos + them.vel * 0.12 - me.pos);
        let far = to.length();
        // Toward the nearest, as near as a club is long, over good planks.
        let brave = me.rest == 0;
        let keep = if brave { 17.0 } else { 34.0 };
        let blur = self.party.between(seat, 1.0, 14.0);
        let care = self.party.between(seat, 1.0, 0.45);
        let (mut best, mut least) = (Keys::default(), f32::MAX);
        for way in 0..9 {
            let step = if way == 8 {
                Vec2::ZERO
            } else {
                Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_4)
            };
            // Where the feet go on to, whatever is pressed now.
            let slid = self.tip * tuning.barrel.slide * 0.2 + me.vel * 0.06;
            let mut cost = 0.0;
            for (reach, share) in [(6.0, 1.0), (13.0, 0.8), (21.0, 0.35)] {
                cost += self.safe(me.pos + step * reach + slid) * share * care;
            }
            let then = (me.pos + step * 12.0).distance(them.pos);
            cost += (then - keep).abs() * 0.8;
            cost += self.party.rng.range_f32(0.0, blur);
            if cost < least {
                (best, least) = (Keys::toward(step), cost);
            }
        }
        let faces = me.facing().dot(soon.normalized());
        let near = far < 25.0 && faces > self.party.between(seat, 0.85, 0.5);
        if near && me.rest == 0 && me.stun == 0 {
            best.a = !self.party.keys[seat].a;
        } else if far < 28.0 && brave && faces <= 0.85 {
            // Turned to face them, which running toward them does.
            let turned = Keys::toward(to);
            if self.safe(me.pos + turned.way() * 9.0) < 20.0 {
                best = turned;
            }
        }
        // Out of a corner with holes all round, by a hop.
        let stuck = self.safe(me.pos) > 10.0 && self.safe(me.pos + best.way() * 13.0) > 40.0;
        if stuck {
            let across = (0..8)
                .map(|way| Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_4))
                .min_by(|a, b| {
                    let land = |way: Vec2| self.safe(me.pos + way * 40.0);
                    land(*a).total_cmp(&land(*b))
                });
            if let Some(way) = across {
                best = Keys::toward(way);
                best.b = me.vel.normalized().dot(way) > 0.5 && !self.party.keys[seat].b;
            }
        }
        best
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.party.phase == Phase::Ready {
            return;
        }
        let rules = &tuning.barrel;
        self.swing(tuning);
        for seat in 0..SEATS {
            if self.fell[seat].is_some() {
                continue;
            }
            let (keys, pressed) = (self.party.keys[seat], self.party.pressed[seat]);
            let slide = self.tip * rules.slide;
            let me = &mut self.players[seat];
            let able = me.stun == 0 && self.blow[seat] == 0;
            if pressed.a && able && me.rest == 0 {
                me.swing = steps(0.3);
                me.rest = steps(rules.blow_rest);
                self.blow[seat] = steps(LANDS);
            } else if pressed.b && able && me.grounded() && me.rest <= steps(rules.blow_rest) {
                me.hop(rules.hop);
                me.rest = me.rest.max(steps(rules.hop_rest));
                events.push(Event::Jumped { seat });
            }
            // Slower with the club up, and it all slides the way the lid leans.
            let speed = if me.swing > 0 {
                rules.run * 0.4
            } else {
                rules.run
            };
            me.run(keys.way(), speed, rules.grip);
            if me.grounded() {
                me.pos += slide * DT;
            }
            if self.blow[seat] > 0 {
                self.blow[seat] -= 1;
                if self.blow[seat] == 0 && self.party.playing() {
                    self.lands(tuning, seat, events);
                }
            }
        }
        for one in 0..SEATS {
            for other in one + 1..SEATS {
                if self.fell[one].is_none() && self.fell[other].is_none() {
                    let (a, b) = two(&mut self.players, one, other);
                    part(a, b, RADIUS * 2.0);
                }
            }
        }
        if !self.party.playing() {
            return;
        }
        self.rot(tuning, events);
        let gone: Vec<usize> = (0..SEATS)
            .filter(|&seat| {
                let me = &self.players[seat];
                self.fell[seat].is_none() && me.grounded() && !self.holds(me.pos)
            })
            .collect();
        for &seat in &gone {
            let through = self.players[seat].pos.length() < LID - 14.0;
            self.fell[seat] = Some((self.party.tick, through));
            self.places[seat] = self.party.out(seat, events);
        }
        let left: Vec<usize> = (0..SEATS)
            .filter(|&seat| self.fell[seat].is_none())
            .collect();
        match left.len() {
            // All at once is a win for each of the last.
            0 => self.party.win(gone, events),
            1 => self.party.win(left, events),
            _ => {}
        }
    }

    fn stance(&self, _tuning: &Tuning, seat: usize) -> Stance {
        let me = &self.players[seat];
        let mut stance = Stance::new(seat, me.pos.at_height(me.up), me.heading);
        stance.beat = self.party.tick;
        let Some((since, through)) = self.fell[seat] else {
            stance.ground = Ground::Board {
                at: self.on_lid(Vec2::ZERO, 0.0),
                turn: tipped(self.tip),
            };
            if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
                stance.cheer(self.party.tick);
                return stance;
            }
            // The right hand has the club, and the left goes with it.
            let lift = self.lift(seat);
            stance.arms = Arms::Aim([(0.5 + lift * 0.5, 0.5), (ARM_LOW + lift * 0.5, 0.05)]);
            if me.stun > 0 {
                stance.doing = Doing::Reels {
                    lean: -0.5,
                    left: me.stun,
                };
            } else if me.swing > 0 {
                stance.lean = if lift > 0.0 { -0.12 } else { 0.3 };
            }
            return stance;
        };
        stance.arms = Arms::Up;
        let ago = self.party.tick.saturating_sub(since) as f32 * DT;
        let falls = |ago: f32| 60.0 * ago + 210.0 * ago * ago;
        if through {
            // Down among the sweets, up to the chest.
            let floor = 58.0;
            stance.doing = Doing::Flies;
            stance.feet = if falls(ago) > floor {
                self.on_lid(me.pos * 0.9, -76.0)
            } else {
                self.on_lid(me.pos, me.up - falls(ago))
            };
            return stance;
        }
        // Over the edge, round once and flat on its back in the snow, and then
        // up to see the rest.
        let out = me.pos.normalized() * (12.0 + 40.0 * ago.min(0.8));
        let from = self.on_lid(me.pos, me.up) + out.at_height(0.0);
        stance.feet = from - vec3(0.0, 0.0, falls(ago).min(DROP));
        stance.heading = (-out).angle();
        let lands = 0.72;
        if ago < lands {
            stance.arms = Arms::Out;
            stance.doing = Doing::Tumbles {
                angle: -(std::f32::consts::TAU + FLAT) * ago / lands,
            };
        } else if ago < lands + 0.9 {
            let left = steps(lands + 0.9 - ago);
            stance.arms = Arms::Out;
            stance.doing = Doing::Lies { left };
        }
        stance
    }

    fn is_in(&self, seat: usize) -> bool {
        self.fell[seat].is_none()
    }

    fn check(&self) -> Result<(), String> {
        for (seat, me) in self.players.iter().enumerate() {
            if self.fell[seat].is_none() && me.pos.length() > LID + 60.0 {
                return Err(format!("player {seat} is at {:?}, off the lid", me.pos));
            }
        }
        if self.tip.length() > 0.31 {
            return Err(format!("the lid leans {:?}", self.tip));
        }
        Ok(())
    }

    fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        let camera = Self::camera();
        d.clear(HORIZON);
        d.scene(camera)
            .light(LIGHT)
            .shadows(320.0)
            .soft()
            .baked(CORNERS)
            .tint(WARM, COOL)
            .haze(HORIZON.with_alpha(150), 430.0, 820.0)
            .sky(SKY, HORIZON);
        self.draw_square(d);
        self.draw_barrel(d);
        for seat in 0..SEATS {
            self.draw_player(seat, tuning, d);
        }
        if self.party.phase == Phase::Over {
            fx::confetti(d, self.party.phase_tick, vec3(0.0, 0.0, 30.0), 120.0);
        }
        d.end_scene();
        let me = &self.players[0];
        let on = self.fell.iter().filter(|fell| fell.is_none()).count();
        let words = Words {
            go: "SMASH!",
            how: "BREAK THE PLANKS UNDER THE OTHERS",
            keys: "{a}: SWING   {b}: HOP",
            line: Some(format!("{on} ON THE BARREL")),
            won: Some(match self.party.winners[..] {
                [0] => "YOU RULE THE CATS!".to_string(),
                [seat] => format!("{} RULES THE CATS", COLORS[seat].1),
                _ => "ALL DOWN AT ONCE!".to_string(),
            }),
            you: Some(self.on_lid(me.pos, me.up + 27.0)),
            out: Some(format!("DOWN, {} OF 8", ordinal(self.places[0]))),
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x86a9d4);
const HORIZON: Color = Color::hex(0xdfe6ee);
const ROPES: Color = Color::hex(0xd9b67a);
const SWEETS: [&str; 5] = ["sweet_0", "sweet_1", "sweet_2", "sweet_3", "sweet_4"];
const PLANKS: [&str; 3] = ["plank_0", "plank_1", "plank_2"];

impl Barrel {
    fn draw_square(&self, d: &mut DrawList) {
        draw_town(d);
        let tick = self.party.tick;
        // People round the square, in whatever they dressed up in.
        let fans = (0..40u32).map(|one| {
            let angle = one as f32 / 40.0 * std::f32::consts::TAU;
            let (sin, cos) = trig::sin_cos(angle);
            let at = vec3(
                cos * (212.0 + (one * 17 % 23) as f32),
                sin * 172.0 - 16.0,
                -DROP,
            );
            (at, angle + std::f32::consts::PI)
        });
        fx::crowd(d, tick, self.party.phase == Phase::Over, fans);
        // The sweets that have come down lie under the barrel.
        let gone = (self.planks.iter())
            .filter(|plank| matches!(plank, Plank::Gone(since) if tick > since + 50))
            .count() as u32;
        for sweet in 0..(gone * 3).min(150) {
            let angle = sweet as f32 * 2.4;
            let (sin, cos) = trig::sin_cos(angle % std::f32::consts::TAU);
            let far = 10.0 + (sweet as f32).sqrt() * 11.0;
            d.solid(
                SWEETS[sweet as usize % 5],
                vec3(cos * far, sin * far + 30.0, -DROP + 3.0),
            )
            .turn(angle % 3.0)
            .no_shadow()
            .tag("sweet", sweet);
        }
        // Snow, a little of it.
        for flake in 0..60u32 {
            let life = 380.0 + fx::chance(flake) * 200.0;
            let age = (tick as f32 + flake as f32 * 31.0) / life;
            let (share, own) = (age.fract(), flake + age as u32 * 60);
            let x = (fx::chance(own) * 2.0 - 1.0) * 260.0;
            let y = -230.0 + fx::chance(own + 200) * 380.0;
            let sway = trig::sin(tick as f32 * 0.03 + flake as f32) * 8.0;
            d.solid("puff", vec3(x + sway, y, 90.0 - share * 230.0))
                .scale(0.8 + fx::chance(flake + 7) * 0.7)
                .no_shadow()
                .tag("flake", flake);
        }
    }

    fn draw_barrel(&self, d: &mut DrawList) {
        let turn = tipped(self.tip);
        let middle = self.on_lid(Vec2::ZERO, 0.0);
        d.solid("staves", middle).orient(turn).tag("barrel", 0);
        for name in HOOPS {
            d.solid(name, middle)
                .orient(turn)
                .no_shadow()
                .tag("hoop", 0);
        }
        for name in INSIDE {
            d.solid(name, middle)
                .orient(turn)
                .no_shadow()
                .tag("inside", 0);
        }
        for (id, plank) in self.planks.iter().enumerate() {
            let at = middle_of(id);
            let half_way = Turn3::about_z(std::f32::consts::PI);
            let tone = (id / ACROSS * 5 + id % ACROSS * 7) % 3;
            let id = id as u32;
            // Some lie the other way round, so that no two look the same.
            let laid = if id.is_multiple_of(2) {
                turn
            } else {
                turn * half_way
            };
            match *plank {
                Plank::None => {}
                Plank::There(worn) if worn < SPLIT_AT => {
                    let name = match worn {
                        0 => PLANKS[tone],
                        1 => "plank_worn",
                        _ => "plank_bad",
                    };
                    d.solid(name, self.on_lid(at, 0.0))
                        .orient(laid)
                        .tag("plank", id);
                }
                Plank::There(_) => {
                    // In two, each half sagging to the break.
                    for (side, own) in [(1.0f32, Turn3::NONE), (-1.0, half_way)] {
                        let sag = Turn3::about(vec3(0.0, 1.0, 0.0), side * 0.17);
                        d.solid("plank_half", self.on_lid(at + vec2(side * 0.6, 0.0), -2.6))
                            .orient(turn * sag * own)
                            .tag("plank", id);
                    }
                }
                Plank::Gone(since) => {
                    // Splinters and sweets fly up, and down again.
                    let ago = self.party.tick.saturating_sub(since) as f32 * DT;
                    if ago > 1.1 {
                        continue;
                    }
                    for bit in 0..8u32 {
                        let (sin, cos) =
                            trig::sin_cos((id * 7 + bit * 11) as f32 % std::f32::consts::TAU);
                        let speed = 18.0 + (bit * 13 % 7) as f32 * 7.0;
                        let up = (95.0 + (bit * 5 % 4) as f32 * 22.0) * ago - 230.0 * ago * ago;
                        let off = at + vec2(cos, sin) * (speed * ago);
                        let (name, size) = if bit < 3 {
                            ("plank_half", 0.45)
                        } else {
                            (SWEETS[(id + bit) as usize % 5], 1.0)
                        };
                        d.solid(name, self.on_lid(off, up))
                            .orient(
                                Turn3::about_z(ago * 9.0 + bit as f32)
                                    * Turn3::about(vec3(1.0, 0.0, 0.0), ago * 7.0 + bit as f32),
                            )
                            .scale(size)
                            .no_shadow()
                            .tag("bit", id * 8 + bit);
                    }
                }
            }
        }
        // Four ropes to one hook, on a beam.
        let hook = vec3(0.0, 0.0, ROPE);
        for (rope, angle) in [-0.35f32, 3.5, 4.35, 5.1].into_iter().enumerate() {
            // None of them in front, where they would hide somebody.
            let way = Vec2::from_angle(angle);
            let end = self.on_lid(way * (LID + 4.0), -4.0);
            stick(d, end, hook, 2.4, ROPES, ("rope", rope as u32));
        }
        for side in [-150.0, 150.0] {
            d.solid("bough", hook + vec3(side, 0.0, 8.0)).tag("beam", 0);
        }
    }

    /// How far up the club is to point: over the shoulder, up, and down on the
    /// planks as it lands, and back.
    fn lift(&self, seat: usize) -> f32 {
        let swing = self.players[seat].swing;
        let swung = steps(0.3) as f32 - swing as f32;
        // The arm takes a step or two to come down.
        let falls = steps(LANDS) as f32 - 3.0;
        if swing < 4 {
            0.95
        } else if swung < falls {
            0.95 + 0.7 * swung / falls
        } else {
            -0.7
        }
    }

    fn draw_player(&self, seat: usize, tuning: &Tuning, d: &mut DrawList) {
        let me = &self.players[seat];
        let toy = self.party.bodies[seat].draw(d, &self.stance(tuning, seat));
        if self.fell[seat].is_some() {
            return;
        }
        if seat == 0 {
            d.solid("ring", self.on_lid(me.pos, 0.5))
                .orient(tipped(self.tip))
                .no_shadow()
                .shine(0.8)
                .tag("ring", 0);
        }
        // The club goes on from the hand, and turns twice as far as the arm.
        let lift = (self.party.bodies[seat].aim(1).0 - ARM_LOW) * 2.0;
        let club = Turn3::about(vec3(0.0, 1.0, 0.0), -lift);
        toy.solid(d, "club", (toy.hand(1), toy.body.1 * club));
        let swung = steps(0.3) as f32 - me.swing as f32;
        let struck = me.swing > 0 && swung >= steps(LANDS) as f32;
        if struck {
            let at = self.on_lid(me.pos + me.facing() * 20.0, 1.0);
            let since = (swung - steps(LANDS) as f32) as u32;
            fx::dust(d, at, since, seat as u32, "dust");
        }
        if me.stun > 0 {
            fx::stars(d, toy.over(), self.party.tick, seat as u32);
        }
    }
}

/// What stands still: the square, its houses and what is put out for the day.
fn draw_town(d: &mut DrawList) {
    let low = vec3(0.0, 0.0, -DROP);
    for (id, name) in TOWN_SQUARE.into_iter().enumerate() {
        d.solid(name, low).no_shadow().tag("snow", id as u32);
    }
    let row: [&[&'static str]; 5] = [&TOWN_0, &TOWN_1, &TOWN_2, &TOWN_3, &TOWN_4];
    for id in 0..9u32 {
        let x = (id as f32 - 4.0) * 90.0;
        for &name in row[id as usize * 2 % 5] {
            d.solid(name, low + vec3(x, -290.0, 0.0))
                .no_shadow()
                .tag("house", id);
        }
    }
    for (id, (name, x, y, turn, scale)) in [
        ("lamp_post", -176.0, -196.0, 0.0, 1.0),
        ("lamp_post", 176.0, -196.0, 0.0, 1.0),
        ("twigs", -108.0, -214.0, 0.0, 1.2),
        ("twigs", 108.0, -214.0, 1.0, 1.2),
        ("bale", -246.0, -120.0, 0.7, 1.0),
        ("bale", -262.0, -92.0, 1.2, 1.0),
        ("bale", 250.0, -112.0, -0.6, 1.0),
        ("bale", 266.0, -84.0, -1.1, 1.0),
        ("pine_c", -300.0, -170.0, 0.0, 0.9),
        ("pine_c", 304.0, -170.0, 1.0, 0.9),
    ]
    .into_iter()
    .enumerate()
    {
        d.solid(name, low + vec3(x, y, 0.0))
            .turn(turn)
            .scale(scale)
            .tag("behind", id as u32);
    }
    // Flags across the front of the houses.
    for part in 0..6u32 {
        d.solid(
            "flags_dk",
            low + vec3(-330.0 + part as f32 * 110.0, -236.0, 84.0),
        )
        .no_shadow()
        .tag("flags", part);
    }
}
