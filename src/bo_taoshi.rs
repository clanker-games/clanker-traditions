//! Bo-taoshi: two teams of four, each with a tall pole of its own to keep up
//! and the other's to bring down. Jump onto theirs, climb, and hang to one
//! side; hug the foot of yours, and shove and kick them off it.
//!
//! The camera looks at the field from its long side: your pole is on the left,
//! at `-POLE_X`, and theirs on the right.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Figure, RED, WHITE, along, ring, tipped};
use crate::fx;
use crate::hud::{self, Words};
use crate::look::{COOL, CORNERS, LIGHT, WARM};
use crate::party::{Event, Keys, Party, Phase, Play, mates, team};
use crate::scenery::{FIELD, SCHOOL_JP};
use crate::walker::{RADIUS, Walker, part, turned, two};
use crate::{SEATS, Tuning, steps};

pub const HALF: Vec2 = vec2(172.0, 78.0);
const POLE_X: f32 = 100.0;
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
            .light(LIGHT)
            .shadows(340.0)
            .soft()
            .baked(CORNERS)
            .tint(WARM, COOL)
            .haze(HORIZON.with_alpha(110), 700.0, 1300.0)
            .sky(SKY, HORIZON);
        draw_ground(d);
        let tick = self.party.tick;
        fx::crowd(d, tick, self.party.phase == Phase::Over, fans());
        draw_petals(d, tick);
        for (id, pole) in self.poles.iter().enumerate() {
            d.solid(["goal_pole_0", "goal_pole_1"][id], foot(id).at_height(0.0))
                .orient(tipped(pole.tip))
                .tag("pole", id as u32);
        }
        for (seat, me) in self.fighters.iter().enumerate() {
            let mut figure = Figure::new(seat, me.body.pos.at_height(me.body.up), me.body.heading);
            figure.shirt = Some([RED, WHITE][team(seat)]);
            figure.legs = me.body.legs;
            figure.beat = tick;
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
                let head = me.body.pos.at_height(me.body.up + 16.0);
                fx::stars(d, head, tick, seat as u32);
                let since = steps(tuning.bo_taoshi.stun).saturating_sub(me.body.stun);
                fx::dust(d, me.body.pos.at_height(1.0), since, seat as u32, "dust");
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
                if me.on.is_none() {
                    figure.cheer(tick);
                }
            }
            if me.on.is_none() && me.body.up < 1.0 {
                let feet = me.body.pos.at_height(0.0);
                fx::trail(d, feet, me.body.vel, tick, seat as u32, "dust");
            }
            if seat == 0 && me.on.is_none() {
                ring(d, me.body.pos.at_height(0.0));
            }
            figure.draw(d);
        }
        if self.party.phase == Phase::Over {
            fx::confetti(d, self.party.phase_tick, vec3(0.0, 0.0, 30.0), 160.0);
        }
        d.end_scene();
        let degrees = |id: usize| (self.poles[id].tip.length() * 57.3).min(60.0) as u32;
        let me = &self.fighters[0];
        let keys = match me.on {
            Some(1) => "PULL IT OVER   {b}: KICK   {a}: LET GO",
            Some(_) => "LEAN IT BACK   {b}: KICK   {a}: LET GO",
            None => "{a}: JUMP AND GRAB   {b}: SHOVE",
        };
        let words = Words {
            go: "GO!",
            how: "HANG ON THEIR POLE, AND HOLD YOURS UP",
            keys,
            line: Some(format!(
                "YOUR POLE {}   THEIRS {}   DOWN AT 60",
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

/// The rest of the school, under the awnings and along the lines.
fn fans() -> impl Iterator<Item = (Vec3, f32)> {
    (0..40u32).map(|one| {
        let own = fx::chance(one);
        if one < 24 {
            let side = if one % 2 == 0 { -1.0 } else { 1.0 };
            let x = side * (24.0 + (one / 2) as f32 * 14.5 + own * 5.0);
            (vec3(x, -128.0 - (one % 3) as f32 * 9.0, 0.0), 1.57)
        } else {
            let side = if one % 2 == 0 { -1.0 } else { 1.0 };
            let y = -96.0 + ((one - 24) / 2) as f32 * 18.0;
            let turn = if side < 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            (vec3(side * (208.0 + own * 12.0), y, 0.0), turn)
        }
    })
}

/// Petals come down off the trees and go across the field.
fn draw_petals(d: &mut DrawList, tick: u32) {
    for petal in 0..46u32 {
        let life = 420.0 + fx::chance(petal) * 260.0;
        let age = (tick as f32 + petal as f32 * 37.0) / life;
        let share = age.fract();
        let own = petal + age as u32 * 46;
        let x = (fx::chance(own) * 2.0 - 1.0) * 270.0 + share * 60.0;
        let y = -190.0 + fx::chance(own + 200) * 300.0;
        let sway = trig::sin(tick as f32 * 0.05 + petal as f32);
        d.solid("petal", vec3(x + sway * 5.0, y, 74.0 * (1.0 - share) + 0.4))
            .orient(Turn3::about_z(sway + petal as f32) * Turn3::about(vec3(1.0, 0.0, 0.0), sway))
            .scale(1.5)
            .no_shadow()
            .tag("petal", petal);
    }
}

/// What stands still.
fn draw_ground(d: &mut DrawList) {
    for (id, name) in FIELD.into_iter().enumerate() {
        d.solid(name, Vec3::ZERO)
            .no_shadow()
            .tag("ground", id as u32);
    }
    d.solid("field_lines", Vec3::ZERO)
        .no_shadow()
        .shine(0.35)
        .tag("line", 0);
    for (id, name) in SCHOOL_JP.into_iter().enumerate() {
        d.solid(name, vec3(0.0, -330.0, 0.0))
            .no_shadow()
            .tag("school", id as u32);
    }
    for tree in 0..12u32 {
        let side = if tree.is_multiple_of(2) { -1.0 } else { 1.0 };
        let at = vec3(
            side * (76.0 + tree as f32 * 27.0),
            -206.0 - (tree * 37 % 40) as f32,
            0.0,
        );
        d.solid(["cherry_a", "cherry_b"][tree as usize / 2 % 2], at)
            .turn(tree as f32)
            .scale(0.95 + fx::chance(tree) * 0.2)
            .no_shadow()
            .tag("tree", tree);
        d.solid("fallen", at + vec3(4.0, 8.0, 0.0))
            .turn(tree as f32)
            .no_shadow()
            .tag("tree", tree);
    }
    for (id, (name, x, y, turn)) in [
        ("tent_0", -150.0, -150.0, 0.0),
        ("tent_1", -66.0, -154.0, 0.0),
        ("tent_1", 66.0, -154.0, 0.0),
        ("tent_0", 150.0, -150.0, 0.0),
        ("taiko", 0.0, -140.0, 0.0),
        ("mast", -210.0, -120.0, 0.0),
        ("mast", -40.0, -170.0, 0.0),
        ("mast", 130.0, -176.0, 0.0),
        ("mast", 238.0, -116.0, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        d.solid(name, vec3(x, y, 0.0))
            .turn(turn)
            .tag("behind", id as u32);
    }
    // Lines of flags from mast to mast.
    for (id, (from, to)) in [
        (vec2(-210.0, -120.0), vec2(-40.0, -170.0)),
        (vec2(-40.0, -170.0), vec2(130.0, -176.0)),
        (vec2(130.0, -176.0), vec2(238.0, -116.0)),
    ]
    .into_iter()
    .enumerate()
    {
        let way = to - from;
        d.solid("flags_jp", from.at_height(73.0))
            .turn(way.angle())
            .scale(way.length() / 170.0)
            .no_shadow()
            .tag("flags", id as u32);
    }
}
