//! Burning ball: two teams of four with sticks, at night, and the ball is on
//! fire. It is the only light. Where it lies it burns the floor away, and the
//! fire creeps on from there, so the ground shrinks until one goal decides it.
//!
//! Yours defend the left end and play to the right.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, BLUE, Doing, RED, Stance, dimmed, ring, sun};
use crate::fx;
use crate::hud::{self, Words};
use crate::party::{Event, Keys, Party, Phase, Play, mates, team};
use crate::walker::{RADIUS, Walker, part, two};
use crate::{SEATS, Tuning, steps};

/// The floor is tiles.
pub const CELL: f32 = 20.0;
pub const ACROSS: usize = 18;
pub const DEEP: usize = 10;
pub const HALF: Vec2 = vec2(180.0, 100.0);
/// Half as wide as a goal.
pub const MOUTH: f32 = 42.0;
const BALL: f32 = 5.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BurningBallTuning {
    pub run: f32,
    pub grip: f32,
    pub strike: f32,
    pub loft: f32,
    pub strike_rest: f32,
    pub stun: f32,
    pub slow: f32,
    pub burn: f32,
    pub gates: f32,
    pub creep: f32,
    pub creep_late: f32,
    pub flies: f32,
    pub back: f32,
    pub time: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ball {
    pub pos: Vec2,
    pub vel: Vec2,
    pub up: f32,
    pub rise: f32,
    /// Who struck it last.
    pub from: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tile {
    /// With the seconds the ball has lain on it.
    Whole(f32),
    /// Since a tick.
    Burnt(u32),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BurningBall {
    pub party: Party,
    pub players: Vec<Walker>,
    /// Ticks until one who fell through is back, or 0.
    pub fallen: Vec<u32>,
    pub ball: Ball,
    /// In rows from the far left.
    pub floor: Vec<Tile>,
    /// The tick the fire takes the next tile.
    pub creeps_at: u32,
}

fn tile_at(pos: Vec2) -> Option<usize> {
    let x = ((pos.x + HALF.x) / CELL).floor();
    let y = ((pos.y + HALF.y) / CELL).floor();
    let inside = (0.0..ACROSS as f32).contains(&x) && (0.0..DEEP as f32).contains(&y);
    inside.then(|| y as usize * ACROSS + x as usize)
}

fn middle_of(tile: usize) -> Vec2 {
    vec2(
        ((tile % ACROSS) as f32 + 0.5) * CELL - HALF.x,
        ((tile / ACROSS) as f32 + 0.5) * CELL - HALF.y,
    )
}

/// The goal a team plays to.
fn goal(side: usize) -> Vec2 {
    vec2(if side == 0 { HALF.x } else { -HALF.x }, 0.0)
}

impl BurningBall {
    pub fn new(seed: u64, tuning: &Tuning) -> BurningBall {
        let mut round = BurningBall {
            party: Party::new(seed),
            players: Vec::new(),
            fallen: Vec::new(),
            ball: Ball {
                pos: Vec2::ZERO,
                vel: Vec2::ZERO,
                up: 0.0,
                rise: 0.0,
                from: None,
            },
            floor: Vec::new(),
            creeps_at: 0,
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    pub fn camera() -> Camera3 {
        Camera3::look(vec3(0.0, 300.0, 288.0), vec3(0.0, 8.0, 0.0)).angle(0.6)
    }

    /// Whether there is floor at `pos`. Past the edge there is ground.
    pub fn floor_at(&self, pos: Vec2) -> bool {
        tile_at(pos).is_none_or(|tile| matches!(self.floor[tile], Tile::Whole(_)))
    }

    fn burn(&mut self, tile: usize) {
        self.floor[tile] = Tile::Burnt(self.party.tick);
    }

    /// The fire goes from a hole to a tile beside it, sooner as time goes on.
    fn creep(&mut self, tuning: &Tuning) {
        if self.party.tick < self.creeps_at {
            return;
        }
        let rules = &tuning.burning_ball;
        let late = (self.party.phase_tick as f32 * DT / rules.time).min(1.0);
        let wait = rules.creep + (rules.creep_late - rules.creep) * late;
        self.creeps_at = self.party.tick + steps(wait).max(1);
        let edge: Vec<usize> = (0..self.floor.len())
            .filter(|&tile| {
                matches!(self.floor[tile], Tile::Whole(_)) && {
                    let at = middle_of(tile);
                    [(CELL, 0.0), (-CELL, 0.0), (0.0, CELL), (0.0, -CELL)]
                        .iter()
                        .any(|&(x, y)| !self.floor_at(at + vec2(x, y)))
                }
            })
            .collect();
        if !edge.is_empty() {
            let tile = edge[self.party.rng.index(edge.len())];
            self.burn(tile);
        }
    }

    /// Seconds until the goals open: behind their gates until then, so that no
    /// go is over before it has begun.
    fn shut(&self, tuning: &Tuning) -> f32 {
        let ran = match self.party.phase {
            Phase::Ready => 0.0,
            Phase::Playing => self.party.phase_tick as f32 * DT,
            Phase::Over => f32::MAX,
        };
        tuning.burning_ball.gates - ran
    }

    /// The whole tile nearest to `pos`.
    fn whole_near(&self, pos: Vec2) -> Vec2 {
        (0..self.floor.len())
            .filter(|&tile| matches!(self.floor[tile], Tile::Whole(_)))
            .map(middle_of)
            .min_by(|a, b| a.distance(pos).total_cmp(&b.distance(pos)))
            .unwrap_or(pos)
    }

    fn strike(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.burning_ball;
        let me = &mut self.players[seat];
        me.swing = steps(0.2);
        me.rest = steps(rules.strike_rest);
        let (from, facing) = (me.pos, me.facing());
        let off = self.ball.pos - from;
        if off.length() < 25.0 && self.ball.up < 18.0 && off.normalized().dot(facing) > -0.1 {
            // A blow that is near enough toward the goal goes to the goal.
            let to = goal(team(seat)) - self.ball.pos;
            let mut way = facing;
            if to.normalized().dot(facing) > 0.8 {
                let reach = to.length();
                let spot = (self.ball.pos + facing * reach).y.clamp(-MOUTH, MOUTH) * 0.8;
                way = (goal(team(seat)) + vec2(0.0, spot) - self.ball.pos).normalized();
            }
            self.ball.vel = way * rules.strike;
            self.ball.rise = rules.loft;
            self.ball.up = self.ball.up.max(0.1);
            self.ball.from = Some(seat);
            events.push(Event::Struck { seat });
        }
        // The stick trips one of the others too.
        for other in mates(1 - team(seat)) {
            let them = &self.players[other];
            let off = them.pos - from;
            if self.fallen[other] == 0
                && off.length() < 20.0
                && off.normalized().dot(facing) > 0.6
                && them.stun == 0
            {
                self.players[other].knock(facing * 50.0, steps(rules.stun));
                events.push(Event::Bumped { seat, other });
            }
        }
    }

    fn roll(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let rules = &tuning.burning_ball;
        let mouth = if self.shut(tuning) > 0.0 { -1.0 } else { MOUTH };
        let ball = &mut self.ball;
        ball.pos += ball.vel * DT;
        if ball.up > 0.0 || ball.rise > 0.0 {
            ball.rise -= 420.0 * DT;
            ball.up += ball.rise * DT;
            if ball.up <= 0.0 {
                ball.up = 0.0;
                ball.rise = if ball.rise < -50.0 {
                    -ball.rise * 0.45
                } else {
                    0.0
                };
            }
        } else {
            let speed = ball.vel.length();
            let slower = (speed - (rules.slow * speed + 12.0) * DT).max(0.0);
            ball.vel = ball.vel.normalized() * slower;
        }
        // Off the sides, and off the ends but for the goals.
        if ball.pos.y.abs() > HALF.y - BALL {
            ball.pos.y = ball.pos.y.clamp(-HALF.y + BALL, HALF.y - BALL);
            ball.vel.y *= -0.7;
        }
        if ball.pos.x.abs() > HALF.x - BALL && ball.pos.y.abs() > mouth {
            ball.pos.x = ball.pos.x.clamp(-HALF.x + BALL, HALF.x - BALL);
            ball.vel.x *= -0.7;
        }
        // Off whoever is in the way: at a run they push it on ahead.
        for (seat, me) in self.players.iter().enumerate() {
            if self.fallen[seat] > 0 || ball.up > 16.0 {
                continue;
            }
            let off = ball.pos - me.pos;
            let far = off.length();
            let near = RADIUS + BALL;
            if far < near {
                let way = if far > 0.001 { off / far } else { me.facing() };
                ball.pos = me.pos + way * near;
                let closing = (me.vel - ball.vel).dot(way);
                if closing > 0.0 {
                    ball.vel += way * (closing * 1.25);
                }
            }
        }
        ball.pos.y = ball.pos.y.clamp(-HALF.y + BALL, HALF.y - BALL);
        if ball.pos.y.abs() > mouth {
            ball.pos.x = ball.pos.x.clamp(-HALF.x + BALL, HALF.x - BALL);
        }
        // What it lies on burns; what is burnt it falls through, if it is slow.
        let (pos, speed, up) = (ball.pos, ball.vel.length(), ball.up);
        let Some(tile) = tile_at(pos) else {
            return;
        };
        match &mut self.floor[tile] {
            Tile::Whole(heat) if up < 4.0 => {
                *heat += DT;
                if *heat >= rules.burn {
                    self.burn(tile);
                    events.push(Event::Cracked);
                }
            }
            Tile::Burnt(_) if up < 1.0 && speed < rules.flies => {
                // Another one is thrown in, near the middle.
                let at = self.whole_near(Vec2::ZERO);
                self.ball = Ball {
                    pos: at,
                    vel: Vec2::ZERO,
                    up: 70.0,
                    rise: 0.0,
                    from: None,
                };
            }
            _ => {}
        }
    }

    /// The arrows that bring a bot nearest to `to` and not into a hole.
    fn steers(&mut self, seat: usize, to: Vec2, blur: f32) -> Keys {
        let from = self.players[seat].pos;
        if from.distance(to) < 4.0 && self.floor_at(from) {
            return Keys::default();
        }
        let (mut best, mut least) = (Keys::default(), f32::MAX);
        for way in 0..8 {
            let step = Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_4);
            let mut cost = (from + step * 12.0).distance(to);
            for (reach, price) in [(9.0, 90.0), (17.0, 45.0), (26.0, 14.0)] {
                if !self.floor_at(from + step * reach) {
                    cost += price;
                }
            }
            cost += self.party.rng.range_f32(0.0, blur);
            if cost < least {
                (best, least) = (Keys::toward(step), cost);
            }
        }
        best
    }

    /// How much of the ball's light falls at a place.
    fn lit(&self, at: Vec2) -> f32 {
        let far = at.distance(self.ball.pos);
        let near = (1.0 - far / 225.0).max(0.0);
        // The fire flickers.
        let flicker = 1.0 + 0.05 * trig::sin(self.party.tick as f32 * 0.7);
        (0.17 + near * near * 1.05 * flicker).min(1.0)
    }
}

/// How far out the arm with the stick is as that is straight ahead, and how far
/// it goes with it to either side.
const ARM_OUT: f32 = -0.2;
const ARM_SWEEP: f32 = 0.7;

impl Play for BurningBall {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, _tuning: &Tuning) {
        self.floor = vec![Tile::Whole(0.0); ACROSS * DEEP];
        self.fallen = vec![0; SEATS];
        self.creeps_at = 0;
        self.ball = Ball {
            pos: vec2(0.0, 0.0),
            vel: Vec2::ZERO,
            up: 0.0,
            rise: 0.0,
            from: None,
        };
        self.players.clear();
        for seat in 0..SEATS {
            let side = if team(seat) == 0 { -1.0 } else { 1.0 };
            let (x, y) = [(48.0, 0.0), (84.0, -46.0), (84.0, 46.0), (150.0, 0.0)][seat / 2];
            let heading = if team(seat) == 0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            self.players.push(Walker::at(vec2(x * side, y), heading));
        }
    }

    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys {
        let mut keys = self.party.keys[seat];
        keys.a = false;
        if self.fallen[seat] > 0 {
            return Keys::default();
        }
        let side = team(seat);
        let me = self.players[seat].clone();
        let to_goal = (goal(side) - self.ball.pos).normalized();
        let off = self.ball.pos - me.pos;
        // A blow, when the ball is in reach and it would go the right way.
        let looks = self.party.looks(seat, 0.06, 0.3);
        if looks {
            let near = off.length() < 22.0 && self.ball.up < 16.0;
            let strict = self.party.between(seat, 0.72, 0.1);
            let right_way = me.facing().dot(to_goal) > strict;
            let clears = self.ball.pos.x * (goal(side).x.signum()) < -HALF.x * 0.55
                && me.facing().dot(to_goal) > 0.0;
            keys.a = near
                && me.rest == 0
                && off.normalized().dot(me.facing()) > 0.0
                && (right_way || clears);
        } else {
            return keys;
        }
        // The nearest of the team goes for the ball, another waits behind it,
        // one ahead, and one keeps the goal.
        let mut order: Vec<usize> = mates(side).filter(|&mate| self.fallen[mate] == 0).collect();
        let soon = self.ball.pos + self.ball.vel * 0.35;
        order.sort_by(|&a, &b| {
            let far = |mate: usize| {
                let pos = self.players[mate].pos;
                // Those past the ball have farther to go to be behind it.
                pos.distance(soon - to_goal * 14.0)
            };
            far(a).total_cmp(&far(b))
        });
        let home = goal(1 - side);
        let place = order.iter().position(|&mate| mate == seat).unwrap_or(0);
        let last = (order.iter().copied())
            .min_by(|&a, &b| {
                let far = |mate: usize| self.players[mate].pos.distance(home);
                far(a).total_cmp(&far(b))
            })
            .unwrap_or(seat);
        let to = if place == 0 {
            let behind = soon - to_goal * 13.0;
            // Round the ball rather than through it.
            if off.dot(to_goal) < -2.0 {
                let aside = to_goal.perpendicular() * if off.y > 0.0 { -20.0 } else { 20.0 };
                soon - to_goal * 20.0 + aside
            } else if me.pos.distance(behind) < 9.0 {
                self.ball.pos + to_goal * 20.0
            } else {
                behind
            }
        } else if seat == last {
            let y = (self.ball.pos.y * 0.5).clamp(-MOUTH, MOUTH);
            home + vec2(-home.x.signum() * 16.0, y)
        } else if place == 1 {
            self.ball.pos - to_goal * 46.0 + vec2(0.0, 18.0)
        } else {
            self.ball.pos + to_goal * 60.0 - vec2(0.0, self.ball.pos.y * 0.7)
        };
        let to = vec2(
            to.x.clamp(-HALF.x + 8.0, HALF.x - 8.0),
            to.y.clamp(-HALF.y + 8.0, HALF.y - 8.0),
        );
        let blur = self.party.between(seat, 1.0, 16.0);
        let strikes = keys.a;
        let mut keys = self.steers(seat, to, blur);
        keys.a = strikes;
        let _ = tuning;
        keys
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.party.phase == Phase::Ready {
            return;
        }
        let rules = &tuning.burning_ball;
        for seat in 0..SEATS {
            if self.fallen[seat] > 0 {
                self.fallen[seat] -= 1;
                if self.fallen[seat] == 0 {
                    // Back up at their own end.
                    let end = goal(1 - team(seat)) * 0.8;
                    let at = self.whole_near(end);
                    let heading = self.players[seat].heading;
                    self.players[seat] = Walker::at(at, heading);
                }
                continue;
            }
            let (keys, pressed) = (self.party.keys[seat], self.party.pressed[seat]);
            if pressed.a && self.players[seat].rest == 0 && self.players[seat].stun == 0 {
                self.strike(tuning, seat, events);
            }
            let me = &mut self.players[seat];
            me.run(keys.way(), rules.run, rules.grip);
            me.pos.x = me.pos.x.clamp(-HALF.x, HALF.x);
            me.pos.y = me.pos.y.clamp(-HALF.y, HALF.y);
            let pos = me.pos;
            if !self.floor_at(pos) && self.party.playing() {
                self.fallen[seat] = steps(rules.back);
                self.players[seat].vel = Vec2::ZERO;
                events.push(Event::Stumbled { seat });
            }
        }
        for one in 0..SEATS {
            for other in one + 1..SEATS {
                if self.fallen[one] > 0 || self.fallen[other] > 0 {
                    continue;
                }
                let (a, b) = two(&mut self.players, one, other);
                part(a, b, RADIUS * 2.0);
            }
        }
        for me in &mut self.players {
            me.pos.x = me.pos.x.clamp(-HALF.x, HALF.x);
            me.pos.y = me.pos.y.clamp(-HALF.y, HALF.y);
        }
        if !self.party.playing() {
            return;
        }
        if self.party.phase_tick == steps(rules.gates) {
            events.push(Event::Go);
        }
        self.roll(tuning, events);
        self.creep(tuning);
        let late = self.party.phase_tick as f32 * DT >= rules.time;
        if self.ball.pos.x.abs() > HALF.x + BALL || late {
            // In the end it is lost by those it is nearer to.
            let side = usize::from(self.ball.pos.x < 0.0);
            self.party.win(mates(side).collect(), events);
        }
    }

    fn stance(&self, tuning: &Tuning, seat: usize) -> Stance {
        let (me, falls) = (&self.players[seat], self.fallen[seat]);
        let mut feet = me.pos.at_height(me.up);
        if falls > 0 {
            let ago = steps(tuning.burning_ball.back).saturating_sub(falls) as f32 * DT;
            feet.z -= ago * 40.0 + ago * ago * 200.0;
        }
        let mut stance = Stance::new(seat, feet, me.heading);
        // Seen a little better than the street is: a player must be found.
        stance.lit = Some((self.lit(me.pos).max(0.3).sqrt()).min(0.86));
        stance.beat = self.party.tick;
        stance.shirt = Some([RED, BLUE][team(seat)]);
        let sweep = self.sweep(seat);
        if falls > 0 {
            stance.doing = Doing::Flies;
            stance.arms = Arms::Up;
        } else if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
            stance.cheer(self.party.tick);
        } else {
            // The right hand has the stick, and the left goes with it.
            let (left, right) = (
                (1.0, 0.1 - sweep * 0.5),
                (1.05, ARM_OUT + sweep * ARM_SWEEP),
            );
            stance.arms = Arms::Aim([left, right]);
            if me.stun > 0 {
                stance.doing = Doing::Reels {
                    lean: 0.9,
                    left: me.stun,
                };
            } else if me.swing > 0 {
                stance.lean = 0.15;
            }
        }
        stance
    }

    fn is_in(&self, _seat: usize) -> bool {
        true
    }

    fn check(&self) -> Result<(), String> {
        let Ball { pos, up, .. } = self.ball;
        if pos.x.abs() > HALF.x + 30.0 || pos.y.abs() > HALF.y || !(0.0..200.0).contains(&up) {
            return Err(format!("the ball is at {pos:?}, {up} up"));
        }
        for (seat, me) in self.players.iter().enumerate() {
            if me.pos.x.abs() > HALF.x || me.pos.y.abs() > HALF.y {
                return Err(format!("player {seat} is at {:?}", me.pos));
            }
        }
        Ok(())
    }

    fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        let camera = Self::camera();
        d.clear(NIGHT);
        d.scene(camera)
            // It comes from where the camera is, so that every face that is
            // seen takes the ball's light by how near the ball is, and with
            // none of it is night: see `sun`.
            .light(vec3(-0.12, 0.7, 0.7))
            .soft()
            .baked(3.2)
            .tint(Color::rgba(255, 176, 90, 44), Color::rgba(20, 28, 74, 190))
            .sky(NIGHT, DUSK);
        self.draw_floor(tuning, d);
        for (seat, me) in self.players.iter().enumerate() {
            self.draw_player(seat, me, tuning, d);
        }
        self.draw_ball(d);
        if self.party.phase == Phase::Over {
            fx::confetti(d, self.party.phase_tick, vec3(0.0, 0.0, 30.0), 160.0);
        }
        d.end_scene();
        d.finish().glow(3, 0.9);
        let me = &self.players[0];
        let whole = (self.floor.iter())
            .filter(|tile| matches!(tile, Tile::Whole(_)))
            .count();
        let share = whole * 100 / self.floor.len();
        let words = Words {
            go: "PLAY!",
            how: "KNOCK THE BALL OF FIRE INTO THEIR GOAL",
            keys: "{a}: STRIKE THE WAY YOU FACE",
            line: Some(match self.shut(tuning) {
                left if left > 0.0 => format!("THE GOALS OPEN IN {left:.0}"),
                _ => format!("SCORE ON THE RIGHT   {share}% FLOOR"),
            }),
            won: Some(match self.party.winners.first() {
                Some(0) => "YOUR TEAM SCORES!".to_string(),
                _ => "THEY SCORE".to_string(),
            }),
            you: Some(me.pos.at_height(28.0)),
            out: None,
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const NIGHT: Color = Color::hex(0x0d1230);
const DUSK: Color = Color::hex(0x262c5e);
const STONE: Color = Color::hex(0xc49a72);
const STONE_TOO: Color = Color::hex(0xb58a64);
const EDGE: Color = Color::hex(0x7c6656);
const WALL: Color = Color::hex(0xc7a27c);
const EMBER: Color = Color::hex(0xff6a1e);
const STREET: Color = Color::hex(0x1b2146);
const PIT: Color = Color::hex(0x2a0f0c);
const CASAS: [&str; 4] = ["casa_0", "casa_1", "casa_2", "casa_3"];
const FANS: [&str; 6] = ["fan_0", "fan_1", "fan_2", "fan_3", "fan_4", "fan_5"];
const FLAMES: [&str; 3] = ["flame_0", "flame_1", "flame_2"];
const TEAMS: [Color; 2] = [Color::hex(0xe04a3c), Color::hex(0x4c86e8)];

fn mixed(a: Color, b: Color, share: f32) -> Color {
    let of = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share) as u8;
    Color::rgb(of(a.r, b.r), of(a.g, b.g), of(a.b, b.b))
}

impl BurningBall {
    /// A block that only the ball lights.
    fn block(
        &self,
        d: &mut DrawList,
        at: Vec3,
        size: Vec3,
        color: Color,
        tag: (&'static str, u32),
    ) {
        d.block(at, size, dimmed(color, self.lit(at.ground())))
            .shine(0.8)
            .no_shadow()
            .tag(tag.0, tag.1);
    }

    fn draw_floor(&self, tuning: &Tuning, d: &mut DrawList) {
        d.block(
            vec3(0.0, 0.0, -46.0),
            vec3(HALF.x * 2.0 + 90.0, HALF.y * 2.0 + 90.0, 4.0),
            PIT,
        )
        .shine(1.0)
        .no_shadow()
        .tag("pit", 0);
        // The street round it, in the dark.
        for side in [-1.0f32, 1.0] {
            d.block(
                vec3(side * (HALF.x + 324.0), 0.0, -30.0),
                vec3(600.0, 1200.0, 48.0),
                STREET,
            )
            .no_shadow()
            .shine(0.8)
            .tag("street", 0);
            d.block(
                vec3(0.0, side * (HALF.y + 308.0), -30.0),
                vec3(HALF.x * 2.0 + 60.0, 600.0, 48.0),
                STREET,
            )
            .no_shadow()
            .shine(0.8)
            .tag("street", 1);
        }
        for (id, tile) in self.floor.iter().enumerate() {
            let at = middle_of(id);
            let plain = if (id % ACROSS + id / ACROSS).is_multiple_of(2) {
                STONE
            } else {
                STONE_TOO
            };
            let lit = dimmed(plain, self.lit(at));
            let (down, color) = match *tile {
                Tile::Whole(heat) => {
                    let hot = (heat / tuning.burning_ball.burn).min(1.0);
                    (0.0, mixed(lit, EMBER, hot * 0.85))
                }
                Tile::Burnt(since) => {
                    let ago = self.party.tick.saturating_sub(since) as f32 * DT;
                    if ago > 0.6 {
                        continue;
                    }
                    (ago * ago * 110.0, mixed(EMBER, PIT, ago / 0.6))
                }
            };
            d.block(
                at.at_height(-5.0 - down),
                vec3(CELL - 0.8, CELL - 0.8, 10.0),
                color,
            )
            .surface("cobble")
            .surface_at(at.at_height(0.0))
            .shine(0.8)
            .no_shadow()
            .tag("tile", id as u32);
        }
        // The ends, each in the color of the team that keeps it.
        for (side, color) in TEAMS.into_iter().enumerate() {
            let x = goal(1 - side).x;
            let out = x.signum();
            for piece in 0..6 {
                let y = -MOUTH + (piece as f32 + 0.5) * MOUTH / 3.0;
                let at = vec3(x + out * 12.0, y, -5.0);
                self.block(
                    d,
                    at,
                    vec3(23.0, MOUTH / 3.0 - 0.6, 10.0),
                    color,
                    ("goal", side as u32),
                );
            }
            // The gate goes down into the ground as it opens.
            let up = self.shut(tuning).clamp(-0.5, 0.0) * 40.0;
            if up > -20.0 {
                self.block(
                    d,
                    vec3(x + out * 3.0, 0.0, 6.0 + up),
                    vec3(5.0, MOUTH * 2.0, 14.0),
                    WALL,
                    ("gate", side as u32),
                );
            }
            for end in [-1.0f32, 1.0] {
                let at = vec3(x + out * 4.0, end * (MOUTH + 3.0), 12.0);
                self.block(d, at, vec3(6.0, 6.0, 26.0), color, ("post", side as u32));
                let wide = HALF.y - MOUTH - 6.0;
                let at = vec3(x + out * 5.0, end * (MOUTH + 6.0 + wide / 2.0), 2.0);
                self.block(d, at, vec3(9.0, wide, 14.0), EDGE, ("edge", side as u32));
            }
        }
        for piece in 0..12u32 {
            let x = -HALF.x + (piece as f32 + 0.5) * HALF.x / 6.0;
            for (row, y, high) in [(0, -HALF.y - 5.0, 14.0), (1, HALF.y + 4.0, 5.0)] {
                let at = vec3(x, y, high / 2.0 - 5.0);
                let size = vec3(HALF.x / 6.0 - 0.6, 8.0, high);
                self.block(d, at, size, EDGE, ("edge", 2 + row));
            }
            // Houses along the street, with a lamp in the windows.
            let foot = vec2(x, -HALF.y - 38.0);
            self.stands(
                d,
                CASAS[(piece * 5 % 4) as usize],
                foot.at_height(-5.0),
                0.0,
                self.lit(foot + vec2(0.0, 24.0)),
                ("house", piece),
            );
        }
        // Cut paper on strings over the street, that moves in the air.
        for piece in 0..6u32 {
            let x = -HALF.x + piece as f32 * 60.0;
            let sway = trig::sin(self.party.tick as f32 * 0.04 + x) * 0.16;
            let at = vec3(x, -HALF.y - 9.0, 39.0);
            d.solid("paper", at)
                .orient(Turn3::about(vec3(1.0, 0.0, 0.0), sway))
                .sun(sun(self.lit(at.ground() + vec2(30.0, 0.0)) + 0.16))
                .no_shadow()
                .tag("paper", piece);
        }
        // Clay lamps on the corners, and pots by the walls.
        for (id, (x, y)) in [
            (-196.0, -108.0),
            (196.0, -108.0),
            (-196.0, 108.0),
            (196.0, 108.0),
        ]
        .into_iter()
        .enumerate()
        {
            let flicker = 0.94 + 0.06 * trig::sin(self.party.tick as f32 * 0.4 + x);
            d.solid("lamp", vec3(x, y, -5.0))
                .scale(1.25 * flicker)
                .no_shadow()
                .tag("lamp", id as u32);
        }
        for pot in 0..6u32 {
            let x = -150.0 + pot as f32 * 60.0;
            let at = vec2(x, -HALF.y - 13.0);
            let name = if pot % 2 == 0 { "pot_a" } else { "pot_b" };
            self.stands(
                d,
                name,
                at.at_height(-5.0),
                pot as f32,
                self.lit(at),
                ("pot", pot),
            );
        }
        // Those who came to watch, to each side in the dark.
        let over = self.party.phase == Phase::Over;
        for one in 0..26u32 {
            let side = if one % 2 == 0 { -1.0 } else { 1.0 };
            let own = fx::chance(one);
            let at = vec2(
                side * (HALF.x + 42.0 + own * 14.0),
                -88.0 + (one / 2) as f32 * 14.5,
            );
            let beat =
                trig::sin(self.party.tick as f32 * if over { 0.24 } else { 0.1 } + own * 6.0);
            let up = if over {
                beat.abs() * 7.0
            } else {
                (beat - 0.4).max(0.0) * 4.0
            };
            let turn = if side < 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            self.stands(
                d,
                FANS[one as usize * 5 % 6],
                at.at_height(up - 5.0),
                turn,
                self.lit(at) + 0.12,
                ("fan", one),
            );
        }
    }

    /// A solid that only the ball lights, `lit` as `lit` gives it.
    fn stands(
        &self,
        d: &mut DrawList,
        name: &'static str,
        at: Vec3,
        turn: f32,
        lit: f32,
        tag: (&'static str, u32),
    ) {
        d.solid(name, at)
            .turn(turn)
            .sun(sun(lit))
            .no_shadow()
            .tag(tag.0, tag.1);
    }

    /// Where the stick is, curved at its end, that sweeps from the right, 1, to
    /// the left.
    fn sweep(&self, seat: usize) -> f32 {
        let swing = self.players[seat].swing;
        if swing > 0 {
            swing as f32 / steps(0.2) as f32 * 2.0 - 1.0
        } else {
            0.5
        }
    }

    fn draw_player(&self, seat: usize, me: &Walker, tuning: &Tuning, d: &mut DrawList) {
        let falls = self.fallen[seat];
        let stance = self.stance(tuning, seat);
        if stance.feet.z < -44.0 {
            return;
        }
        let toy = self.party.bodies[seat].draw(d, &stance);
        if seat == 0 && falls == 0 {
            ring(d, me.pos.at_height(0.2));
        }
        // Down from the hand to the ground, and round.
        let down = Turn3::about(vec3(0.0, 1.0, 0.0), 0.62);
        let sweep = (self.party.bodies[seat].aim(1).1 - ARM_OUT) / ARM_SWEEP;
        let turn = toy.body.1 * Turn3::about_z(sweep * 1.2) * down;
        toy.solid(d, "stick", (toy.hand(1), turn));
        if me.stun > 0 && falls == 0 {
            fx::stars(d, toy.over(), self.party.tick, seat as u32);
        }
    }

    fn draw_ball(&self, d: &mut DrawList) {
        let tick = self.party.tick as f32;
        let at = self.ball.pos.at_height(self.ball.up + BALL);
        let spin = Turn3::about(vec3(0.6, 0.5, 0.6), (tick * 0.21) % std::f32::consts::TAU);
        for name in ["ember", "cloth"] {
            d.solid(name, at).orient(spin).no_shadow().tag("ball", 0);
        }
        // Flames lick up, and trail behind it; sparks fly off.
        let back = self.ball.vel * -0.05;
        for lick in 0..18u32 {
            let life = (tick * 0.045 + lick as f32 / 18.0 * 3.0).fract();
            let (sin, cos) = trig::sin_cos(lick as f32 * 2.4 + tick * 0.02);
            let size = (1.0 - life) * 7.0 + 0.2;
            let off = vec3(
                cos * 3.4 * (1.0 - life) + back.x * life * 1.7,
                sin * 3.4 * (1.0 - life) + back.y * life * 1.7,
                1.0 + life * 24.0,
            );
            d.solid(FLAMES[(life * 2.99) as usize], at + off)
                .scale(size)
                .no_shadow()
                .tag("flame", lick);
        }
        for spark in 0..9u32 {
            let life = (tick * 0.021 + spark as f32 / 9.0).fract();
            let own = spark + 9 * (tick * 0.021 + spark as f32 / 9.0) as u32;
            let (sin, cos) = trig::sin_cos(fx::chance(own) * std::f32::consts::TAU);
            let far = life * (10.0 + 18.0 * fx::chance(own + 50));
            let off = vec3(cos * far, sin * far, 6.0 + life * 34.0);
            d.solid("spark", at + off + (back * life).at_height(0.0))
                .scale((1.0 - life) * 1.1 + 0.05)
                .shine(1.0)
                .no_shadow()
                .tag("spark", spark);
        }
    }
}
