//! Bo-taoshi: two teams of four, each with a tall pole of its own to keep up
//! and the other's to bring down. Jump onto theirs, climb, and hang to one
//! side; hug the foot of yours, and shove and kick them off it.
//!
//! The camera looks at the field from its long side: your pole is on the left,
//! at `-POLE_X`, and theirs on the right.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Figure, along, ring, stick, tipped};
use crate::hud::{self, Words};
use crate::look::INK;
use crate::party::{Event, Keys, Party, Phase, Play, mates, team};
use crate::walker::{RADIUS, Walker, part, turned, two};
use crate::{SEATS, Tuning, steps};

pub const HALF: Vec2 = vec2(172.0, 78.0);
const POLE_X: f32 = 100.0;
const POLE: f32 = 84.0;
/// As far as anyone climbs.
const TOP: f32 = 70.0;
/// A pole that leans this far, 60 degrees, is down: what the real game calls
/// 30 degrees over the ground.
pub const DOWN: f32 = 1.05;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoTaoshiTuning {
    pub run: f32,
    pub grip: f32,
    pub jump: f32,
    pub boost: f32,
    pub climb: f32,
    pub pull: f32,
    pub weight: f32,
    pub planted: f32,
    pub brace: f32,
    pub stiff: f32,
    pub shove: f32,
    pub shove_rest: f32,
    pub stun: f32,
    pub tire_from: f32,
    pub time: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fighter {
    pub body: Walker,
    /// The pole they hang on, 0 yours and 1 theirs, how high, and on which
    /// side of it.
    pub on: Option<usize>,
    pub high: f32,
    pub side: Vec2,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pole {
    pub tip: Vec2,
    pub tipping: Vec2,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoTaoshi {
    pub party: Party,
    pub fighters: Vec<Fighter>,
    pub poles: Vec<Pole>,
}

fn foot(pole: usize) -> Vec2 {
    vec2(if pole == 0 { -POLE_X } else { POLE_X }, 0.0)
}

impl BoTaoshi {
    pub fn new(seed: u64, tuning: &Tuning) -> BoTaoshi {
        let mut round = BoTaoshi {
            party: Party::new(seed),
            fighters: Vec::new(),
            poles: Vec::new(),
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    pub fn camera() -> Camera3 {
        // From far off, with a narrow lens, so that a pole that is upright
        // looks it.
        Camera3::look(vec3(0.0, 352.0, 268.0), vec3(0.0, 2.0, 25.0)).angle(0.52)
    }

    /// Whether `seat` holds up their own pole: on the ground, by its foot, and
    /// not running past.
    pub fn braces(&self, seat: usize) -> bool {
        let me = &self.fighters[seat];
        me.on.is_none()
            && me.body.stun == 0
            && me.body.grounded()
            && me.body.vel.length() < 45.0
            && me.body.pos.distance(foot(team(seat))) < 21.0
    }

    /// How much strength those who brace have left, from 1 down.
    fn fresh(&self, tuning: &Tuning) -> f32 {
        let rules = &tuning.bo_taoshi;
        let ran = self.party.phase_tick as f32 * DT;
        let tired = (ran - rules.tire_from) / (rules.time - rules.tire_from);
        1.0 - tired.clamp(0.0, 1.0)
    }

    fn lean(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let rules = &tuning.bo_taoshi;
        let fresh = self.fresh(tuning);
        for id in 0..2 {
            let holding = mates(id).filter(|&seat| self.braces(seat)).count() as f32;
            let mut pull = Vec2::ZERO;
            for me in &self.fighters {
                if me.on == Some(id) {
                    pull += me.side * (rules.pull * me.high / TOP);
                }
            }
            let pole = &mut self.poles[id];
            let tip = pole.tip.length();
            // The further it leans, the less there is to hold it by.
            // The ground gives as well, so that a pole nobody holds goes at last.
            let firm = (rules.planted + rules.brace * holding) * fresh;
            let hold = firm * (1.0 - 0.55 * tip);
            let push = pole.tip * (rules.weight - hold) + pull - pole.tipping * rules.stiff;
            pole.tipping += push * DT;
            let was = tip;
            pole.tip += pole.tipping * DT;
            if self.party.phase == Phase::Over && was >= DOWN {
                // It goes on down, and lies there.
                let way = pole.tip.normalized();
                pole.tip = way * (was + 1.6 * DT).min(1.5);
                pole.tipping = way * 0.1;
            } else if was < 0.5 && pole.tip.length() >= 0.5 {
                events.push(Event::Cracked);
            }
        }
    }

    /// Who is in front of `seat` and in reach of a shove or a kick.
    fn reaches(&self, seat: usize, other: usize) -> bool {
        let (me, them) = (&self.fighters[seat], &self.fighters[other]);
        if team(seat) == team(other) {
            return false;
        }
        if let Some(pole) = me.on {
            return them.on == Some(pole) && (me.high - them.high).abs() < 24.0;
        }
        let low = match them.on {
            Some(_) => them.high < 38.0,
            None => them.body.up < 16.0,
        };
        let off = them.body.pos - me.body.pos;
        low && off.length() < 23.0 && off.normalized().dot(me.body.facing()) > 0.2
    }

    fn shove(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.bo_taoshi;
        // Shoves tire with everything else, so that it comes to an end.
        let fresh = 0.3 + 0.7 * self.fresh(tuning);
        let me = &self.fighters[seat];
        let (from, facing, hanging) = (me.body.pos, me.body.facing(), me.on.is_some());
        let me = &mut self.fighters[seat].body;
        me.swing = steps(0.18);
        me.rest = steps(rules.shove_rest);
        if !hanging {
            me.vel += facing * 60.0;
        }
        let hit: Vec<usize> = (0..SEATS)
            .filter(|&other| self.reaches(seat, other))
            .collect();
        for other in hit {
            let them = &mut self.fighters[other];
            let mut way = (them.body.pos - from).normalized();
            if let Some(pole) = them.on.take() {
                way = (them.body.pos - foot(pole)).normalized();
                them.body.rise = 30.0;
            }
            if way == Vec2::ZERO {
                way = facing;
            }
            (them.body).knock(way * (rules.shove * fresh), steps(rules.stun * fresh));
            events.push(Event::Bumped { seat, other });
        }
    }

    fn goes(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.bo_taoshi;
        let (keys, pressed) = (self.party.keys[seat], self.party.pressed[seat]);
        if pressed.b && self.fighters[seat].body.rest == 0 && self.fighters[seat].body.stun == 0 {
            self.shove(tuning, seat, events);
        }
        if let Some(pole) = self.fighters[seat].on {
            let leans = self.poles[pole].tip;
            let me = &mut self.fighters[seat];
            me.body.swing = me.body.swing.saturating_sub(1);
            me.body.rest = me.body.rest.saturating_sub(1);
            me.high = (me.high + rules.climb * DT).min(TOP);
            me.body.legs += rules.climb * DT;
            let way = keys.way();
            if way != Vec2::ZERO {
                // Round the pole, to hang on the side that is held.
                let turn = turned(me.side.angle(), way.angle(), 3.6 * DT);
                me.side = Vec2::from_angle(turn);
            }
            let at = along(foot(pole).at_height(0.0), leans, me.high);
            me.body.pos = at.ground() + me.side * 7.0;
            me.body.up = (at.z - 13.0).max(0.0);
            me.body.rise = 0.0;
            me.body.vel = Vec2::ZERO;
            me.body.heading = (-me.side).angle();
            if pressed.a {
                me.on = None;
                me.body.vel = me.side * 60.0;
                me.body.rise = 40.0;
                events.push(Event::Jumped { seat });
            }
            return;
        }
        if pressed.a && self.fighters[seat].body.grounded() && self.fighters[seat].body.stun == 0 {
            // Off somebody's back it is higher.
            let from = self.fighters[seat].body.pos;
            let back = (0..SEATS).any(|other| {
                let them = &self.fighters[other];
                other != seat
                    && them.on.is_none()
                    && them.body.grounded()
                    && them.body.pos.distance(from) < 16.0
            });
            let rise = if back { rules.boost } else { rules.jump };
            self.fighters[seat].body.hop(rise);
            events.push(Event::Jumped { seat });
        }
        let me = &mut self.fighters[seat].body;
        me.run(keys.way(), rules.run, rules.grip);
        me.pos.x = me.pos.x.clamp(-HALF.x, HALF.x);
        me.pos.y = me.pos.y.clamp(-HALF.y, HALF.y);
        // Hands take the pole in a jump.
        let (up, pos, able) = (me.up, me.pos, me.stun == 0);
        if up < 5.0 || !able {
            return;
        }
        for pole in 0..2 {
            let high = up + 15.0;
            let at = along(foot(pole).at_height(0.0), self.poles[pole].tip, high);
            if high < TOP && at.ground().distance(pos) < 14.0 {
                let me = &mut self.fighters[seat];
                me.on = Some(pole);
                me.high = high;
                let side = (pos - at.ground()).normalized();
                me.side = if side == Vec2::ZERO {
                    vec2(1.0, 0.0)
                } else {
                    side
                };
                events.push(Event::Caught { seat });
                break;
            }
        }
    }

    /// Bodies are solid, and so is the foot of a pole.
    fn crowd(&mut self, events: &mut Vec<Event>) {
        for one in 0..SEATS {
            for other in one + 1..SEATS {
                let (a, b) = two(&mut self.fighters, one, other);
                if a.on.is_none()
                    && b.on.is_none()
                    && part(&mut a.body, &mut b.body, RADIUS * 2.0) > 95.0
                {
                    events.push(Event::Bumped { seat: one, other });
                }
            }
        }
        for me in &mut self.fighters {
            for pole in 0..2 {
                let off = me.body.pos - foot(pole);
                let far = off.length();
                if me.on.is_none() && me.body.up < 30.0 && far < 8.5 {
                    let way = if far > 0.001 {
                        off / far
                    } else {
                        vec2(0.0, 1.0)
                    };
                    me.body.pos = foot(pole) + way * 8.5;
                }
            }
        }
    }

    /// A bot on the ground or on the pole it has come to bring down.
    fn attacks(&mut self, seat: usize) -> Keys {
        let me = self.fighters[seat].clone();
        let goal = 1 - team(seat);
        let to = foot(goal) - me.body.pos;
        let foe = self.nearest_foe(seat);
        if let Some(pole) = me.on {
            let tip = self.poles[pole].tip;
            // The way it goes already, or back toward the middle.
            let way = if tip.length() > 0.08 {
                tip.normalized()
            } else {
                -foot(pole).normalized()
            };
            let mut keys = Keys::toward(way);
            keys.b = me.body.rest == 0 && (0..SEATS).any(|other| self.reaches(seat, other));
            return keys;
        }
        let mut keys = Keys::toward(to);
        if to.length() < 17.0 {
            keys = Keys::default();
            keys.a = me.body.grounded() && !self.party.keys[seat].a;
        }
        if let Some(foe) = foe {
            let off = self.fighters[foe].body.pos - me.body.pos;
            let ahead = off.normalized().dot(to.normalized()) > 0.4;
            keys.b =
                ahead && me.body.rest == 0 && self.reaches(seat, foe) && !self.party.keys[seat].b;
        }
        keys
    }

    fn nearest_foe(&self, seat: usize) -> Option<usize> {
        let from = self.fighters[seat].body.pos;
        mates(1 - team(seat)).min_by(|&a, &b| {
            let far = |other: usize| self.fighters[other].body.pos.distance(from);
            far(a).total_cmp(&far(b))
        })
    }

    /// A bot that keeps its own pole up.
    fn defends(&mut self, seat: usize) -> Keys {
        let me = self.fighters[seat].clone();
        let own = team(seat);
        let home = foot(own);
        let climbers: Vec<usize> = mates(1 - own)
            .filter(|&other| self.fighters[other].on == Some(own))
            .collect();
        let hit = me.body.rest == 0
            && !self.party.keys[seat].b
            && (0..SEATS).any(|other| self.reaches(seat, other));
        if me.on == Some(own) {
            // Against the lean, up to them, and off again when they are gone.
            let mut keys = Keys::toward(-self.poles[own].tip);
            keys.b = hit;
            keys.a = climbers.is_empty() && self.poles[own].tip.length() < 0.12;
            return keys;
        }
        // One of them goes up after whoever is out of reach from the ground.
        let high = climbers
            .iter()
            .any(|&other| self.fighters[other].high >= 38.0);
        let up_already = mates(own).any(|mate| self.fighters[mate].on == Some(own));
        let near_most = mates(own)
            .filter(|&mate| self.fighters[mate].on.is_none())
            .min_by(|&a, &b| {
                let far = |mate: usize| self.fighters[mate].body.pos.distance(home);
                far(a).total_cmp(&far(b))
            });
        if high && !up_already && near_most == Some(seat) {
            let to = home - me.body.pos;
            let mut keys = Keys::toward(to);
            if to.length() < 17.0 {
                keys = Keys::default();
                keys.a = me.body.grounded() && !self.party.keys[seat].a;
            }
            return keys;
        }
        // Someone low on the pole, or on their way to it.
        let threat = mates(1 - own)
            .filter(|&other| {
                let them = &self.fighters[other];
                let low = them.on.is_none() || them.on == Some(own) && them.high < 38.0;
                low && them.body.stun == 0 && them.body.pos.distance(home) < 52.0
            })
            .min_by(|&a, &b| {
                let far = |other: usize| self.fighters[other].body.pos.distance(me.body.pos);
                far(a).total_cmp(&far(b))
            });
        if let Some(threat) = threat {
            let to = self.fighters[threat].body.pos - me.body.pos;
            let mut keys = Keys::toward(to);
            keys.b = hit;
            return keys;
        }
        // Nobody near: a hand on the pole, on a side of one's own.
        let spot = home + Vec2::from_angle(seat as f32 * 1.57 + 0.6) * 14.0;
        let to = spot - me.body.pos;
        if to.length() < 5.0 {
            Keys::default()
        } else {
            Keys::toward(to)
        }
    }
}

impl Play for BoTaoshi {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, _tuning: &Tuning) {
        self.poles = vec![
            Pole {
                tip: Vec2::ZERO,
                tipping: Vec2::ZERO,
            };
            2
        ];
        self.fighters.clear();
        for seat in 0..SEATS {
            let own = team(seat);
            let side = if own == 0 { 1.0 } else { -1.0 };
            // The front two attack, the back two stay.
            let place = seat / 2;
            let pos = match place {
                0 => vec2(-62.0 * side, 22.0),
                1 => vec2(-62.0 * side, -22.0),
                2 => vec2(-POLE_X * side + 15.0 * side, 14.0),
                _ => vec2(-POLE_X * side + 15.0 * side, -14.0),
            };
            let heading = if own == 0 { 0.0 } else { std::f32::consts::PI };
            self.fighters.push(Fighter {
                body: Walker::at(pos, heading),
                on: None,
                high: 0.0,
                side: vec2(1.0, 0.0),
            });
        }
    }

    fn think(&mut self, _tuning: &Tuning, seat: usize) -> Keys {
        if !self.party.looks(seat, 0.07, 0.36) {
            let mut keys = self.party.keys[seat];
            // A press is let go of by the next step.
            (keys.a, keys.b) = (false, false);
            return keys;
        }
        // Two attack and two defend, whatever a person does with their own.
        if seat / 2 < 2 {
            self.attacks(seat)
        } else {
            self.defends(seat)
        }
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.party.phase == Phase::Ready {
            return;
        }
        self.lean(tuning, events);
        for seat in 0..SEATS {
            self.goes(tuning, seat, events);
        }
        self.crowd(events);
        // Whoever hangs on a pole that is down is on the ground again.
        for me in &mut self.fighters {
            if let Some(pole) = me.on
                && self.poles[pole].tip.length() >= 1.25
            {
                me.on = None;
                me.body.knock(me.side * 40.0, steps(0.8));
            }
        }
        if !self.party.playing() {
            return;
        }
        let tips = [self.poles[0].tip.length(), self.poles[1].tip.length()];
        let late = self.party.phase_tick as f32 * DT >= tuning.bo_taoshi.time;
        let down = tips.iter().any(|&tip| tip >= DOWN);
        if down || late {
            // The one that leans less has won: both, if they are down at once.
            let won: Vec<usize> = (0..SEATS)
                .filter(|&seat| tips[team(seat)] <= tips[1 - team(seat)])
                .collect();
            if down {
                events.push(Event::Cracked);
            }
            self.party.win(won, events);
        }
    }

    fn is_in(&self, _seat: usize) -> bool {
        true
    }

    fn check(&self) -> Result<(), String> {
        for (seat, me) in self.fighters.iter().enumerate() {
            let pos = me.body.pos;
            if pos.x.abs() > HALF.x + 80.0 || pos.y.abs() > HALF.y + 80.0 || me.body.up > 140.0 {
                return Err(format!("player {seat} is at {pos:?}, {} up", me.body.up));
            }
            if me.on.is_some() && !(0.0..=TOP).contains(&me.high) {
                return Err(format!("player {seat} is {} up a pole", me.high));
            }
        }
        for (id, pole) in self.poles.iter().enumerate() {
            if pole.tip.length() > 1.6 {
                return Err(format!("pole {id} leans {:?}", pole.tip));
            }
        }
        Ok(())
    }

    fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        let camera = Self::camera();
        d.clear(HORIZON);
        d.scene(camera)
            .light(vec3(-0.45, 0.55, 1.1))
            .shadows(330.0)
            .soft()
            .tint(Color::rgba(255, 220, 160, 44), Color::rgba(56, 84, 170, 44))
            .haze(HORIZON.with_alpha(150), 640.0, 1200.0)
            .sky(SKY, HORIZON);
        draw_ground(d);
        for (id, pole) in self.poles.iter().enumerate() {
            let at = |high: f32| along(foot(id).at_height(0.0), pole.tip, high);
            let tag = ("pole", id as u32);
            stick(d, at(0.0), at(POLE), 5.0, WOOD, tag);
            stick(d, at(POLE - 10.0), at(POLE), 6.0, TEAMS[id], tag);
            stick(d, at(34.0), at(38.0), 5.8, TEAMS[id], tag);
        }
        for (seat, me) in self.fighters.iter().enumerate() {
            let mut figure = Figure::new(seat, me.body.pos.at_height(me.body.up), me.body.heading);
            figure.shirt = Some(TEAMS[team(seat)]);
            figure.legs = me.body.legs;
            if let Some(pole) = me.on {
                let tip = self.poles[pole].tip;
                let turn = tipped(tip) * Turn3::about_z((-me.side).angle());
                figure.turn = turn;
                let at = along(foot(pole).at_height(0.0), tip, me.high);
                figure.feet = at + turn.apply(vec3(-8.0, 0.0, -13.0));
                figure.arms = Arms::Ahead;
                if me.body.swing > 0 {
                    figure.legs = 4.9;
                }
            } else if me.body.stun > 0 {
                // Flat on their back, then up.
                let left = me.body.stun as f32 / steps(tuning.bo_taoshi.stun) as f32;
                let back = -1.3 * (left * 2.0).min(1.0);
                figure.turn = figure.turn * Turn3::about(vec3(0.0, 1.0, 0.0), back);
                figure.arms = Arms::Out;
            } else if me.body.swing > 0 || self.braces(seat) {
                figure.arms = Arms::Ahead;
                if self.braces(seat) {
                    let to = foot(team(seat)) - me.body.pos;
                    figure.turn =
                        Turn3::about_z(to.angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), 0.35);
                }
            } else if me.body.up > 1.0 {
                figure.arms = Arms::Up;
            }
            if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
                figure.arms = Arms::Up;
            }
            if seat == 0 && me.on.is_none() {
                ring(d, me.body.pos.at_height(0.0));
            }
            figure.draw(d);
        }
        d.end_scene();
        let degrees = |id: usize| (self.poles[id].tip.length() * 57.3).min(60.0) as u32;
        let me = &self.fighters[0];
        let hint = match me.on {
            Some(1) => "ARROWS HANG TO A SIDE AND PULL   {b} KICKS   {a} LETS GO",
            Some(_) => "YOUR OWN POLE: HANG AGAINST THE LEAN   {b} KICKS   {a} LETS GO",
            None => "{a} JUMPS ONTO A POLE   {b} SHOVES   STAND BY YOURS TO HOLD IT UP",
        };
        let words = Words {
            go: "GO!",
            hint: hint.to_string(),
            line: Some(format!(
                "YOUR POLE LEANS {}   THEIRS {}   DOWN AT 60",
                degrees(0),
                degrees(1)
            )),
            won: Some(match (self.party.winners.len(), &self.party.winners[..]) {
                (SEATS, _) => "BOTH AT ONCE!".to_string(),
                (_, [0, ..]) => "YOUR TEAM WINS!".to_string(),
                _ => "THEIR POLE STANDS".to_string(),
            }),
            you: Some(me.body.pos.at_height(me.body.up + 27.0)),
            out: None,
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x62a4e4);
const HORIZON: Color = Color::hex(0xe9ece2);
const SAND: Color = Color::hex(0xd9c39a);
const SAND_TOO: Color = Color::hex(0xcfb78c);
const GRASS: Color = Color::hex(0x7aa653);
const WOOD: Color = Color::hex(0xc9a36b);
const SCHOOL: Color = Color::hex(0xeae4d6);
const GLASS: Color = Color::hex(0x7fa6c0);
const TRUNK: Color = Color::hex(0x6b4730);
const BLOSSOM: Color = Color::hex(0xf0b3c4);
const TEAMS: [Color; 2] = [Color::hex(0xd8453a), Color::hex(0xf4f1ea)];

fn draw_ground(d: &mut DrawList) {
    d.block(vec3(0.0, -260.0, -12.0), vec3(1800.0, 1300.0, 20.0), GRASS)
        .tag("grass", 0);
    d.block(vec3(0.0, 0.0, -2.0), vec3(430.0, 218.0, 4.0), SAND_TOO)
        .tag("ground", 0);
    d.block(
        vec3(0.0, 0.0, -1.8),
        vec3(HALF.x * 2.0 + 14.0, HALF.y * 2.0 + 14.0, 4.0),
        SAND,
    )
    .tag("ground", 1);
    for side in [-1.0f32, 1.0] {
        let line = |at: Vec3, size: Vec3, d: &mut DrawList| {
            d.block(at, size, INK).no_shadow().tag("line", 0);
        };
        line(
            vec3(0.0, side * (HALF.y + 6.0), 0.4),
            vec3(HALF.x * 2.0 + 14.0, 2.6, 4.0),
            d,
        );
        line(
            vec3(side * (HALF.x + 6.0), 0.0, 0.4),
            vec3(2.6, HALF.y * 2.0 + 14.0, 4.0),
            d,
        );
        // A square of chalk round each pole.
        for edge in [-1.0f32, 1.0] {
            line(
                vec3(side * POLE_X, edge * 34.0, 0.3),
                vec3(70.0, 2.0, 4.0),
                d,
            );
            line(
                vec3(side * POLE_X + edge * 34.0, 0.0, 0.3),
                vec3(2.0, 70.0, 4.0),
                d,
            );
        }
    }
    d.block(vec3(0.0, 0.0, 0.3), vec3(2.0, HALF.y * 2.0, 4.0), INK)
        .no_shadow()
        .tag("line", 1);
    // The school behind the field, and cherry trees.
    d.block(vec3(0.0, -300.0, 38.0), vec3(420.0, 56.0, 76.0), SCHOOL)
        .no_shadow()
        .tag("school", 0);
    for pane in 0..24 {
        let (row, spot) = (pane / 12, pane % 12);
        d.block(
            vec3(
                -192.0 + spot as f32 * 35.0,
                -271.5,
                24.0 + row as f32 * 32.0,
            ),
            vec3(24.0, 2.0, 16.0),
            GLASS,
        )
        .no_shadow()
        .tag("school", 0);
    }
    for tree in 0..10u32 {
        let side = if tree.is_multiple_of(2) { -1.0 } else { 1.0 };
        let at = vec3(
            side * (60.0 + tree as f32 * 32.0),
            -190.0 - (tree * 37 % 40) as f32,
            0.0,
        );
        d.block(at + vec3(0.0, 0.0, 12.0), vec3(6.0, 6.0, 24.0), TRUNK)
            .no_shadow()
            .tag("tree", tree);
        for (off, size) in [
            (vec3(0.0, 0.0, 36.0), 34.0),
            (vec3(14.0, 6.0, 30.0), 22.0),
            (vec3(-13.0, 4.0, 33.0), 24.0),
        ] {
            d.block(at + off, vec3(size, size, size * 0.8), BLOSSOM)
                .turn(tree as f32 + size)
                .no_shadow()
                .tag("tree", tree);
        }
    }
}
