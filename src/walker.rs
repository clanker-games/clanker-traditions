//! A player on the ground: a circle that runs, slides, hops and bumps into the
//! others. The rounds with floors to run on share it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub const RADIUS: f32 = 6.0;
pub const GRAVITY: f32 = 420.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walker {
    pub pos: Vec2,
    pub vel: Vec2,
    /// How high the feet are over the floor, and how fast they rise.
    pub up: f32,
    pub rise: f32,
    /// The way they face, radians clockwise from +x.
    pub heading: f32,
    /// How far their legs have gone, for the drawing.
    pub legs: f32,
    /// Ticks for which they cannot run: knocked back or getting up.
    pub stun: u32,
    /// Ticks left of a blow or a dash, and until the next.
    pub swing: u32,
    pub rest: u32,
}

impl Walker {
    pub fn at(pos: Vec2, heading: f32) -> Walker {
        Walker {
            pos,
            vel: Vec2::ZERO,
            up: 0.0,
            rise: 0.0,
            heading,
            legs: 0.0,
            stun: 0,
            swing: 0,
            rest: 0,
        }
    }

    pub fn grounded(&self) -> bool {
        self.up <= 0.0 && self.rise <= 0.0
    }

    pub fn facing(&self) -> Vec2 {
        Vec2::from_angle(self.heading)
    }

    /// One step: runs `way`, at most `speed`, gaining `grip` units a second
    /// each second. In the air the feet have a quarter of it.
    pub fn run(&mut self, way: Vec2, speed: f32, grip: f32) {
        self.swing = self.swing.saturating_sub(1);
        self.rest = self.rest.saturating_sub(1);
        let grip = if self.grounded() { grip } else { grip * 0.25 };
        if self.stun > 0 {
            self.stun -= 1;
            // They slide to a stop.
            self.ease(Vec2::ZERO, grip * 0.35);
        } else {
            self.ease(way * speed, grip);
            if way.length() > 0.1 {
                self.turn_to(way.angle(), 14.0 * DT);
            }
        }
        self.pos += self.vel * DT;
        if self.grounded() {
            self.legs += self.vel.length() * DT;
        }
        if self.up > 0.0 || self.rise > 0.0 {
            self.rise -= GRAVITY * DT;
            self.up += self.rise * DT;
            if self.up <= 0.0 {
                (self.up, self.rise) = (0.0, 0.0);
            }
        }
    }

    fn ease(&mut self, to: Vec2, grip: f32) {
        let change = to - self.vel;
        let most = grip * DT;
        let asked = change.length();
        self.vel += if asked > most {
            change * (most / asked)
        } else {
            change
        };
    }

    /// Turns to face `angle`, by at most `most`.
    pub fn turn_to(&mut self, angle: f32, most: f32) {
        self.heading = turned(self.heading, angle, most);
    }

    pub fn hop(&mut self, rise: f32) {
        self.rise = rise;
        self.up = self.up.max(0.01);
    }

    /// Knocked back: `push` is added to how they go, and they cannot run for
    /// `stun` ticks.
    pub fn knock(&mut self, push: Vec2, stun: u32) {
        self.vel += push;
        self.stun = self.stun.max(stun);
    }
}

/// `from` turned toward `to` the short way, by at most `most`, and kept
/// between -π and π.
pub fn turned(from: f32, to: f32, most: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let off = (to - from + PI).rem_euclid(TAU) - PI;
    (from + off.clamp(-most, most) + PI).rem_euclid(TAU) - PI
}

/// Pushes two circles apart, each by half, and takes away the speed at which
/// they close, with a little spring. Returns how fast they met.
pub fn part(a: &mut Walker, b: &mut Walker, apart: f32) -> f32 {
    let between = b.pos - a.pos;
    let gap = between.length();
    if gap >= apart || (a.up - b.up).abs() > 16.0 {
        return 0.0;
    }
    let way = if gap > 0.001 {
        between / gap
    } else {
        vec2(1.0, 0.0)
    };
    let half = way * ((apart - gap) * 0.5);
    a.pos += -half;
    b.pos += half;
    let closing = (a.vel - b.vel).dot(way);
    if closing > 0.0 {
        let share = way * (closing * 0.6);
        a.vel += -share;
        b.vel += share;
    }
    closing.max(0.0)
}

/// Two of a list at once.
pub fn two<T>(list: &mut [T], one: usize, other: usize) -> (&mut T, &mut T) {
    assert!(one < other, "{one} and {other} are not in order");
    let (head, tail) = list.split_at_mut(other);
    (&mut head[one], &mut tail[0])
}
