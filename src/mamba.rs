//! Mamba: one player is the snake and hunts the rest inside a chalk square.
//! Whoever is caught holds on behind, and nobody free may pass through the
//! body, so the square fills up with a living wall.
//!
//! The last one free has a few seconds more to stay so: free at the end, they
//! win, and caught, the mamba does.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Figure, ring};
use crate::hud::{self, Words};
use crate::look::{COLORS, INK};
use crate::party::{Event, Keys, Party, Phase, Play};
use crate::walker::{RADIUS, Walker, part, two};
use crate::{SEATS, Tuning, steps};

/// Half the chalk square, which is a little wider than deep.
pub const HALF: Vec2 = vec2(150.0, 102.0);
/// From one back to the next along the snake.
const LINK: f32 = 16.0;
/// How near the body lets anyone.
const THICK: f32 = 11.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MambaTuning {
    pub free: f32,
    pub snake: f32,
    pub quicker: f32,
    pub drag: f32,
    pub grip: f32,
    pub dash: f32,
    pub dash_time: f32,
    pub dash_rest: f32,
    pub sway: f32,
    pub head_start: f32,
    pub outside: f32,
    pub last_stand: f32,
    pub time: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mamba {
    pub party: Party,
    pub runners: Vec<Walker>,
    /// The snake, from its head.
    pub snake: Vec<usize>,
    /// For how many ticks each has been off the square.
    pub astray: Vec<u32>,
    /// The tick the last one free was left alone.
    pub alone: Option<u32>,
}

impl Mamba {
    pub fn new(seed: u64, tuning: &Tuning) -> Mamba {
        let mut round = Mamba {
            party: Party::new(seed),
            runners: Vec::new(),
            snake: Vec::new(),
            astray: Vec::new(),
            alone: None,
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    pub fn head(&self) -> usize {
        self.snake[0]
    }

    pub fn is_free(&self, seat: usize) -> bool {
        !self.snake.contains(&seat)
    }

    fn free(&self) -> Vec<usize> {
        (0..SEATS).filter(|&seat| self.is_free(seat)).collect()
    }

    /// Seconds left of the go, or of the last one's stand.
    fn left(&self, tuning: &Tuning) -> f32 {
        let rules = &tuning.mamba;
        let ran = if self.party.playing() {
            self.party.phase_tick
        } else {
            0
        };
        let whole = rules.time - ran as f32 * DT;
        match self.alone {
            Some(since) => {
                whole.min(rules.last_stand - self.party.tick.saturating_sub(since) as f32 * DT)
            }
            None => whole,
        }
    }

    /// The nearest place to `at` on the body, from the second back, if there
    /// is one.
    fn nearest_on_body(&self, at: Vec2) -> Option<Vec2> {
        let links = self.snake.windows(2).map(|two| {
            let (a, b) = (self.runners[two[0]].pos, self.runners[two[1]].pos);
            let long = b - a;
            let along = (at - a).dot(long) / long.dot(long).max(0.001);
            a + long * along.clamp(0.0, 1.0)
        });
        links.min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
    }

    fn catch(&mut self, seat: usize, events: &mut Vec<Event>) {
        self.snake.push(seat);
        self.runners[seat].stun = 0;
        self.runners[seat].swing = 0;
        self.party.out(seat, events);
        events.push(Event::Caught { seat });
    }

    /// The body follows the head: everyone holds on to the one ahead.
    fn follow(&mut self, tuning: &Tuning) {
        for link in 1..self.snake.len() {
            let (ahead, seat) = (self.snake[link - 1], self.snake[link]);
            let to = self.runners[ahead].pos;
            let sway = self.party.keys[seat].way() * tuning.mamba.sway;
            let me = &mut self.runners[seat];
            let was = me.pos;
            let wants = me.pos + sway * DT;
            let off = wants - to;
            let far = off.length();
            let holds = if far > LINK {
                to + off * (LINK / far)
            } else if far < LINK * 0.7 && far > 0.01 {
                to + off * (LINK * 0.7 / far)
            } else {
                wants
            };
            // One just caught runs round to the end of the snake.
            let step = holds - was;
            let most = 260.0 * DT;
            me.pos = if step.length() > most {
                was + step.normalized() * most
            } else {
                holds
            };
            me.vel = (me.pos - was) * HZ as f32;
            me.legs += me.vel.length() * DT;
            me.turn_to((to - me.pos).angle(), 16.0 * DT);
        }
    }

    pub fn camera(&self) -> Camera3 {
        Camera3::look(vec3(0.0, 206.0, 184.0), vec3(0.0, 14.0, 0.0))
    }
}

impl Play for Mamba {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, _tuning: &Tuning) {
        // As in the yard, whoever won is the next mamba. The first is a bot, so
        // that a person starts by running.
        let head = match self.party.winners[..] {
            [seat, ..] if !self.snake.first().is_some_and(|&was| was == seat) => seat,
            _ => 1 + self.party.rng.index(SEATS - 1),
        };
        self.snake = vec![head];
        self.astray = vec![0; SEATS];
        self.alone = None;
        self.runners.clear();
        let mut spot = 0;
        for seat in 0..SEATS {
            let pos = if seat == head {
                Vec2::ZERO
            } else {
                spot += 1;
                let angle = spot as f32 * std::f32::consts::TAU / 7.0 + self.party.go as f32;
                let way = Vec2::from_angle(angle);
                vec2(way.x * 108.0, way.y * 74.0)
            };
            let heading = if seat == head {
                std::f32::consts::FRAC_PI_2
            } else {
                (-pos).angle()
            };
            self.runners.push(Walker::at(pos, heading));
        }
    }

    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys {
        let me = self.runners[seat].clone();
        let head = self.head();
        if seat == head {
            if !self.party.looks(seat, 0.08, 0.28) {
                return self.party.keys[seat];
            }
            // The nearest, but it does not change its mind for a little.
            let chosen = self.party.minds[seat].mood as usize;
            let far = |other: usize| self.runners[other].pos.distance(me.pos);
            let prey = (self.free().into_iter()).min_by(|&a, &b| {
                let cost = |other: usize| far(other) - if other == chosen { 30.0 } else { 0.0 };
                cost(a).total_cmp(&cost(b))
            });
            let Some(prey) = prey else {
                return Keys::default();
            };
            self.party.minds[seat].mood = prey as f32;
            let lead = self.party.between(seat, 0.5, 0.1) * (far(prey) / 80.0).min(1.0);
            let to = self.runners[prey].pos + self.runners[prey].vel * lead;
            let to = vec2(to.x.clamp(-HALF.x, HALF.x), to.y.clamp(-HALF.y, HALF.y));
            let mut keys = Keys::toward(to - me.pos);
            let ahead = (to - me.pos).normalized().dot(me.facing());
            keys.a = far(prey) < 42.0 && ahead > 0.85 && me.rest == 0 && !self.party.keys[seat].a;
            return keys;
        }
        // Eight ways and standing: the one that is best half a second on.
        if !self.party.looks(seat, 0.07, 0.34) {
            return self.party.keys[seat];
        }
        let hunter = &self.runners[head];
        let then = 0.4;
        let danger = hunter.pos + hunter.vel * (then * 0.7);
        let blur = self.party.between(seat, 2.0, 22.0);
        let (mut best, mut most) = (Keys::default(), f32::MIN);
        for way in 0..9 {
            let step = if way == 8 {
                Vec2::ZERO
            } else {
                Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_4)
            };
            let at = me.pos + step * (tuning.mamba.free * then) + me.vel * 0.05;
            let away = at.distance(danger).min(150.0);
            let wall = (HALF.x - at.x.abs()).min(HALF.y - at.y.abs());
            let mut worth = away - (26.0 - wall).max(0.0) * 3.0;
            // Not into a corner, and round the body rather than into it.
            worth -= at.length() * 0.16;
            if let Some(body) = self.nearest_on_body(at) {
                worth -= (28.0 - body.distance(at)).max(0.0) * 2.0;
            }
            // A crowd is caught together.
            for other in self.free() {
                if other != seat {
                    worth -= (34.0 - self.runners[other].pos.distance(at)).max(0.0) * 0.8;
                }
            }
            worth += self.party.rng.range_f32(-blur, blur);
            if worth > most {
                (best, most) = (Keys::toward(step), worth);
            }
        }
        let close = me.pos.distance(hunter.pos) < self.party.between(seat, 40.0, 26.0);
        best.a = close && me.rest == 0 && !self.party.keys[seat].a;
        best
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.party.phase == Phase::Ready {
            return;
        }
        let rules = &tuning.mamba;
        let head = self.head();
        let since = self.party.phase_tick as f32 * DT;
        for seat in 0..SEATS {
            if seat != head && !self.is_free(seat) {
                continue;
            }
            let (keys, pressed) = (self.party.keys[seat], self.party.pressed[seat]);
            let me = &mut self.runners[seat];
            let mut speed = if seat == head {
                let holding = (self.snake.len() - 1) as f32;
                rules.snake - rules.drag * holding
                    + rules.quicker * (since - rules.head_start).max(0.0)
            } else {
                rules.free
            };
            let mut way = keys.way();
            if seat == head && since < rules.head_start {
                (way, speed) = (Vec2::ZERO, 0.0);
            } else if pressed.a && me.rest == 0 {
                me.swing = steps(rules.dash_time);
                me.rest = steps(rules.dash_rest);
                events.push(Event::Jumped { seat });
            }
            let mut grip = rules.grip;
            if me.swing > 0 {
                speed *= rules.dash;
                grip *= 3.0;
                if way == Vec2::ZERO {
                    way = me.facing();
                }
            }
            me.run(way, speed, grip);
        }
        self.follow(tuning);
        let free = self.free();
        for (at, &one) in free.iter().enumerate() {
            for &other in &free[at + 1..] {
                let (a, b) = two(&mut self.runners, one, other);
                if part(a, b, RADIUS * 2.0) > 60.0 {
                    events.push(Event::Bumped { seat: one, other });
                }
            }
        }
        // Nobody free gets through the body.
        for &seat in &free {
            let at = self.runners[seat].pos;
            if let Some(body) = self.nearest_on_body(at) {
                let off = at - body;
                let far = off.length();
                if far < THICK && far > 0.001 {
                    let way = off / far;
                    let me = &mut self.runners[seat];
                    me.pos = body + way * THICK;
                    let into = me.vel.dot(way).min(0.0);
                    me.vel += way * -into;
                }
            }
        }
        // The head cannot leave. Anyone else may, and it costs them.
        let snake_head = &mut self.runners[head];
        snake_head.pos.x = snake_head.pos.x.clamp(-HALF.x, HALF.x);
        snake_head.pos.y = snake_head.pos.y.clamp(-HALF.y, HALF.y);
        if !self.party.playing() {
            for &seat in &free {
                let me = &mut self.runners[seat];
                me.pos.x = me.pos.x.clamp(-HALF.x - 20.0, HALF.x + 20.0);
                me.pos.y = me.pos.y.clamp(-HALF.y - 20.0, HALF.y + 20.0);
            }
            return;
        }
        for &seat in &free {
            let me = &self.runners[seat];
            let off = me.pos.x.abs() > HALF.x + 2.0 || me.pos.y.abs() > HALF.y + 2.0;
            self.astray[seat] = if off { self.astray[seat] + 1 } else { 0 };
            let touched = me.pos.distance(self.runners[head].pos) < RADIUS * 2.0 + 1.5;
            if touched || self.astray[seat] > steps(rules.outside) {
                self.catch(seat, events);
            }
        }
        let free = self.free();
        if free.is_empty() {
            self.party.win(vec![head], events);
        } else if self.left(tuning) <= 0.0 {
            self.party.win(free, events);
        } else if free.len() == 1 && self.alone.is_none() {
            self.alone = Some(self.party.tick);
        }
    }

    fn is_in(&self, seat: usize) -> bool {
        self.is_free(seat) || seat == self.head()
    }

    fn check(&self) -> Result<(), String> {
        for (seat, me) in self.runners.iter().enumerate() {
            if me.pos.x.abs() > HALF.x + 40.0 || me.pos.y.abs() > HALF.y + 40.0 {
                return Err(format!("player {seat} is at {:?}, off the yard", me.pos));
            }
        }
        for (at, seat) in self.snake.iter().enumerate() {
            if self.snake[..at].contains(seat) {
                return Err(format!("player {seat} is in the snake twice"));
            }
        }
        Ok(())
    }

    fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        let camera = self.camera();
        d.clear(HORIZON);
        d.scene(camera)
            .light(vec3(-0.5, 0.5, 1.1))
            .shadows(280.0)
            .soft()
            .tint(Color::rgba(255, 206, 140, 50), Color::rgba(70, 70, 160, 44))
            .haze(HORIZON.with_alpha(150), 420.0, 1000.0)
            .sky(SKY, HORIZON);
        draw_yard(d);
        let head = self.head();
        for (seat, me) in self.runners.iter().enumerate() {
            let feet = me.pos.at_height(me.up);
            let mut figure = Figure::new(seat, feet, me.heading);
            figure.legs = me.legs;
            let caught = !self.is_free(seat);
            if caught {
                figure.shirt = Some(if seat == head { SNAKE } else { SCALES });
                figure.arms = Arms::Ahead;
            }
            if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
                figure.arms = Arms::Up;
            }
            if me.swing > 0 {
                figure.turn = figure.turn * Turn3::about(vec3(0.0, 1.0, 0.0), 0.35);
            }
            if seat == 0 {
                ring(d, feet);
            }
            figure.draw(d);
            if seat == head {
                // The snake's head: a hood with a long snout, eyes and fangs.
                figure.part(d, vec3(0.5, 0.0, 23.6), vec3(11.0, 11.0, 4.4), SNAKE);
                figure.part(d, vec3(7.6, 0.0, 22.6), vec3(6.0, 8.0, 3.2), SNAKE);
                for side in [-1.0f32, 1.0] {
                    figure.part(d, vec3(4.4, side * 3.6, 26.4), vec3(2.6, 2.6, 2.4), GOLD);
                    figure.part(d, vec3(9.6, side * 2.6, 20.0), vec3(1.2, 1.2, 3.0), INK);
                }
            }
        }
        d.end_scene();
        let left = self.left(tuning).max(0.0);
        let free = self.free().len();
        let mine = head == 0;
        let line = match self.alone {
            Some(_) if self.party.playing() => format!("THE LAST ONE FREE: {left:.0}"),
            _ => format!("{free} FREE   {left:.0}"),
        };
        let words = Words {
            go: "RUN!",
            hint: if mine {
                "YOU ARE THE MAMBA: CATCH THEM ALL   ARROWS RUN   {a} LUNGES".to_string()
            } else {
                "KEEP AWAY FROM THE GREEN HEAD, INSIDE THE LINES   {a} DASHES".to_string()
            },
            line: Some(line),
            won: match self.party.winners[..] {
                [seat] if seat == head && seat == 0 => Some("YOU CAUGHT THEM ALL!".to_string()),
                [seat] if seat == head => Some(format!("{} CAUGHT THEM ALL", COLORS[seat].1)),
                _ => None,
            },
            you: Some(self.runners[0].pos.at_height(28.0)),
            out: Some("CAUGHT! PULL TO BLOCK THEM".to_string()),
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x5fa3e6);
const HORIZON: Color = Color::hex(0xf3e0bd);
const EARTH: Color = Color::hex(0xc27a4a);
const EARTH_TOO: Color = Color::hex(0xb56e41);
const VELD: Color = Color::hex(0xb9a457);
const CHALK: Color = Color::hex(0xf6efe0);
const TRUNK: Color = Color::hex(0x6b4730);
const CROWN: Color = Color::hex(0x6f8f3c);
const WALL: Color = Color::hex(0xe9d9b6);
const ROOF: Color = Color::hex(0x5c86a8);
const DOOR: Color = Color::hex(0xc4503c);
const SNAKE: Color = Color::hex(0x3f9e4a);
const SCALES: Color = Color::hex(0x6cbf5a);
const GOLD: Color = Color::hex(0xffd23c);

fn draw_yard(d: &mut DrawList) {
    d.block(vec3(0.0, -200.0, -12.0), vec3(1800.0, 1200.0, 20.0), VELD)
        .tag("veld", 0);
    let ground = vec3(HALF.x * 2.0 + 90.0, HALF.y * 2.0 + 80.0, 4.0);
    d.block(vec3(0.0, 0.0, -2.2), ground, EARTH_TOO)
        .tag("ground", 0);
    d.block(
        vec3(0.0, 0.0, -1.9),
        vec3(HALF.x * 2.0, HALF.y * 2.0, 4.0),
        EARTH,
    )
    .tag("ground", 1);
    for side in [-1.0f32, 1.0] {
        d.block(
            vec3(0.0, side * HALF.y, 0.2),
            vec3(HALF.x * 2.0 + 4.0, 4.0, 4.4),
            CHALK,
        )
        .no_shadow()
        .tag("line", 0);
        d.block(
            vec3(side * HALF.x, 0.0, 0.2),
            vec3(4.0, HALF.y * 2.0 + 4.0, 4.4),
            CHALK,
        )
        .no_shadow()
        .tag("line", 1);
    }
    // The school behind, and flat-topped trees.
    d.block(vec3(-60.0, -250.0, 26.0), vec3(230.0, 50.0, 52.0), WALL)
        .no_shadow()
        .tag("school", 0);
    d.block(vec3(-60.0, -248.0, 56.0), vec3(250.0, 66.0, 8.0), ROOF)
        .no_shadow()
        .tag("school", 0);
    for door in 0..5 {
        let x = -150.0 + door as f32 * 45.0;
        let (size, color) = if door % 2 == 0 {
            (vec3(16.0, 2.0, 32.0), DOOR)
        } else {
            (vec3(20.0, 2.0, 14.0), ROOF)
        };
        let high = if door % 2 == 0 { 16.0 } else { 30.0 };
        d.block(vec3(x, -224.5, high), size, color)
            .no_shadow()
            .tag("school", 0);
    }
    for (id, (x, y, size)) in [
        (150.0, -210.0, 1.0),
        (255.0, -150.0, 1.2),
        (-265.0, -170.0, 1.1),
        (330.0, -280.0, 1.3),
        (-370.0, -270.0, 1.2),
    ]
    .into_iter()
    .enumerate()
    {
        let id = id as u32;
        d.block(vec3(x, y, 24.0 * size), vec3(7.0, 7.0, 48.0 * size), TRUNK)
            .no_shadow()
            .tag("tree", id);
        d.block(
            vec3(x, y, 52.0 * size),
            vec3(84.0 * size, 62.0 * size, 9.0),
            CROWN,
        )
        .turn(id as f32)
        .no_shadow()
        .tag("tree", id);
        d.block(
            vec3(x + 8.0, y, 60.0 * size),
            vec3(50.0 * size, 40.0 * size, 8.0),
            CROWN,
        )
        .turn(id as f32 + 0.7)
        .no_shadow()
        .tag("tree", id);
    }
}
