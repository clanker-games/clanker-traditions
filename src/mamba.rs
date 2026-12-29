//! Mamba: one player is the snake and hunts the rest inside a chalk square.
//! Whoever is caught holds on behind, and nobody free may pass through the
//! body, so the square fills up with a living wall.
//!
//! The last one free has a few seconds more to stay so: free at the end, they
//! win, and caught, the mamba does.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, SCALES, SNAKE, Stance, ring};
use crate::fx;
use crate::hud::{self, Words};
use crate::look::{COLORS, COOL, CORNERS, LIGHT, WARM};
use crate::party::{Event, Keys, Party, Phase, Play};
use crate::scenery::{HOPSCOTCH, MAMBA_YARD, SCHOOL, TIRES};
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
        for &seat in &free {
            let me = &mut self.runners[seat];
            me.pos.x = me.pos.x.clamp(-HALF.x - 24.0, HALF.x + 24.0);
            me.pos.y = me.pos.y.clamp(-HALF.y - 24.0, HALF.y + 24.0);
        }
        if !self.party.playing() {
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

    fn stance(&self, _tuning: &Tuning, seat: usize) -> Stance {
        let me = &self.runners[seat];
        let mut stance = Stance::new(seat, me.pos.at_height(me.up), me.heading);
        stance.beat = self.party.tick;
        if !self.is_free(seat) {
            let head = seat == self.head();
            stance.shirt = Some(if head { SNAKE } else { SCALES });
            stance.arms = Arms::Ahead;
        }
        if me.swing > 0 {
            stance.lean = 0.35;
        }
        if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
            stance.cheer(self.party.tick);
        }
        stance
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
            .light(LIGHT)
            .shadows(330.0)
            .soft()
            .baked(CORNERS)
            .tint(WARM, COOL)
            .haze(HORIZON.with_alpha(110), 460.0, 1100.0)
            .sky(SKY, HORIZON);
        draw_yard(d);
        fx::crowd(d, self.party.tick, self.party.phase == Phase::Over, fans());
        let head = self.head();
        let tick = self.party.tick;
        for (seat, me) in self.runners.iter().enumerate() {
            let feet = me.pos.at_height(me.up);
            if seat == 0 {
                ring(d, feet);
            }
            let toy = self.party.bodies[seat].draw(d, &self.stance(tuning, seat));
            fx::trail(d, feet, me.vel, tick, seat as u32, "dust");
            if seat == head {
                let nod = trig::sin(tick as f32 * 0.12) * 0.09;
                let lift = Turn3::about(vec3(0.0, 1.0, 0.0), nod);
                let (neck, turn) = toy.head;
                toy.solid(d, "snake_hat", (neck, turn * lift));
            }
        }
        self.draw_snake(d);
        if self.party.phase == Phase::Over {
            fx::confetti(d, self.party.phase_tick, vec3(0.0, 0.0, 30.0), 140.0);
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
            how: if mine {
                "YOU ARE THE MAMBA: CATCH THEM ALL"
            } else {
                "FLEE THE GREEN HEAD, INSIDE THE LINES"
            },
            keys: if mine { "{a}: LUNGE" } else { "{a}: DASH" },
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
impl Mamba {
    /// The body between those who hold on, which nobody may pass, and a tail
    /// that swings.
    fn draw_snake(&self, d: &mut DrawList) {
        let tick = self.party.tick as f32;
        for (link, two) in self.snake.windows(2).enumerate() {
            let (a, b) = (self.runners[two[0]].pos, self.runners[two[1]].pos);
            let along = a - b;
            let wave = trig::sin(tick * 0.2 - link as f32 * 0.9) * 0.8;
            d.solid("snake_joint", ((a + b) * 0.5).at_height(7.2 + wave))
                .turn(along.angle())
                .scale((along.length() / 11.0).clamp(0.9, 1.9))
                .tag("snake", link as u32);
        }
        let last = &self.runners[self.snake[self.snake.len() - 1]];
        let swing = trig::sin(tick * 0.16) * 0.35;
        d.solid(
            "snake_tail",
            (last.pos - last.facing() * 4.0).at_height(7.4),
        )
        .turn(last.heading + swing)
        .tag("snake", 90);
    }
}

/// The rest of the class, along the back line and by the climbing frame.
fn fans() -> impl Iterator<Item = (Vec3, f32)> {
    (0..22u32).map(|one| {
        if one < 14 {
            let across = -118.0 + one as f32 * 17.0 + fx::chance(one) * 6.0;
            (vec3(across, -134.0 - (one % 3) as f32 * 9.0, 0.0), 1.57)
        } else {
            let side = if one % 2 == 0 { -1.0 } else { 1.0 };
            let y = -92.0 + (one - 14) as f32 * 12.0;
            (
                vec3(side * (188.0 + fx::chance(one) * 14.0), y, 0.0),
                if side < 0.0 { 0.0 } else { 3.1 },
            )
        }
    })
}

/// What stands still.
fn draw_yard(d: &mut DrawList) {
    for (id, name) in MAMBA_YARD.into_iter().enumerate() {
        d.solid(name, Vec3::ZERO)
            .no_shadow()
            .tag("ground", id as u32);
    }
    d.solid("mamba_lines", Vec3::ZERO)
        .no_shadow()
        .shine(0.35)
        .tag("line", 0);
    for name in HOPSCOTCH {
        d.solid(name, Vec3::ZERO).no_shadow().tag("line", 1);
    }
    for (id, name) in SCHOOL.into_iter().enumerate() {
        d.solid(name, vec3(-40.0, -262.0, 0.0))
            .tag("school", id as u32);
    }
    for name in TIRES {
        d.solid(name, vec3(206.0, -72.0, 0.0)).tag("tires", 0);
    }
    let stands: [(&'static str, f32, f32, f32, f32); 12] = [
        ("tank", 122.0, -262.0, 0.0, 1.0),
        ("climber", -238.0, -128.0, 0.0, 1.05),
        ("hoop", 172.0, -178.0, 1.9, 1.0),
        ("jacaranda", -196.0, -196.0, 0.4, 1.05),
        ("jacaranda", 222.0, -196.0, 2.0, 0.95),
        ("jacaranda", 70.0, -356.0, 4.0, 1.2),
        ("thorn_a", 300.0, -132.0, 0.0, 1.0),
        ("thorn_b", -320.0, -170.0, 1.0, 1.1),
        ("thorn_a", 400.0, -270.0, 2.2, 1.2),
        ("thorn_b", -420.0, -300.0, 3.0, 1.2),
        ("petals", -196.0, -188.0, 0.0, 1.0),
        ("petals", 222.0, -188.0, 1.5, 0.9),
    ];
    for (id, (name, x, y, turn, scale)) in stands.into_iter().enumerate() {
        d.solid(name, vec3(x, y, 0.0))
            .turn(turn)
            .scale(scale)
            .tag("behind", id as u32);
    }
    for tuft in 0..60u32 {
        let x = (fx::chance(tuft) * 2.0 - 1.0) * 420.0;
        let y = -360.0 + fx::chance(tuft + 500) * 520.0;
        if x.abs() > 236.0 || y < -290.0 {
            d.solid("dry", vec3(x, y, 0.0))
                .turn(tuft as f32)
                .scale(0.8 + fx::chance(tuft + 40) * 0.6)
                .no_shadow()
                .tag("tuft", tuft);
        }
    }
}
