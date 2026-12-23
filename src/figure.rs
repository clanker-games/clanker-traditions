//! The players as every round draws them: painted wooden toys in pieces, a
//! body, a head, a hat, two arms and two legs, from `art/people.py`. They are
//! turned any way, walk on their legs and do with their arms what a round needs.

use engine::prelude::*;

use crate::SEATS;

/// What the arms are doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arms {
    /// They go with the legs.
    Swing,
    /// Straight up: holding on, or waving.
    Up,
    /// Out in front: on a sled, or on someone's back.
    Ahead,
    /// Out to the sides.
    Out,
}

/// The shirts: each seat's own color by its number, and these. A team wears
/// the shirt of the seat whose color it has.
pub const RED: usize = 0;
pub const BLUE: usize = 1;
pub const WHITE: usize = 7;
pub const SNAKE: usize = 8;
pub const SCALES: usize = 9;

const BODIES: [&str; 10] = [
    "body_0", "body_1", "body_2", "body_3", "body_4", "body_5", "body_6", "body_7", "body_8",
    "body_9",
];
const ARMS: [&str; 10] = [
    "arm_0", "arm_1", "arm_2", "arm_3", "arm_4", "arm_5", "arm_6", "arm_7", "arm_8", "arm_9",
];
const HATS: [&str; SEATS] = [
    "hat_0", "hat_1", "hat_2", "hat_3", "hat_4", "hat_5", "hat_6", "hat_7",
];
const HEADS: [&str; 4] = ["head_0", "head_1", "head_2", "head_3"];
/// Whose head each seat has.
const FACES: [usize; SEATS] = [0, 2, 1, 3, 0, 1, 2, 3];
/// Where the limbs hang and the head sits.
const HIP: f32 = 5.0;
const SHOULDER: f32 = 11.2;
pub const NECK: f32 = 11.9;

#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub seat: usize,
    /// Between the feet.
    pub feet: Vec3,
    /// The whole figure's turn. It faces +x with none.
    pub turn: Turn3,
    pub legs: f32,
    pub arms: Arms,
    /// The shirt, when it is not the seat's own. The hat always is.
    pub shirt: Option<usize>,
    /// How much light falls on it, for a round that lights its own scene, or
    /// None for the scene's light.
    pub lit: Option<f32>,
    /// A count of ticks, by which it breathes and waves.
    pub beat: u32,
    /// What the pieces are tagged.
    pub tag: &'static str,
}

impl Figure {
    pub fn new(seat: usize, feet: Vec3, heading: f32) -> Figure {
        Figure {
            seat,
            feet,
            turn: Turn3::about_z(heading),
            legs: 0.0,
            arms: Arms::Swing,
            shirt: None,
            lit: None,
            beat: 0,
            tag: "player",
        }
    }

    /// Where a place on the figure is: ahead of it, to its right and up.
    pub fn place(&self, on: Vec3) -> Vec3 {
        self.feet + self.turn.apply(on)
    }

    /// A solid of the assets that turns with the figure, itself turned `own`.
    pub fn solid(&self, d: &mut DrawList, name: &'static str, on: Vec3, own: Turn3) {
        let piece = d.solid(name, self.place(on)).orient(self.turn * own);
        match self.lit {
            Some(lit) => piece
                .sun(sun(lit))
                .no_shadow()
                .tag(self.tag, self.seat as u32),
            None => piece.tag(self.tag, self.seat as u32),
        }
    }

    /// Jumps for joy, both arms in the air.
    pub fn cheer(&mut self, tick: u32) {
        self.arms = Arms::Up;
        let hop = trig::sin(tick as f32 * 0.17 + self.seat as f32);
        self.feet.z += hop.abs() * 6.0;
        self.beat = tick;
    }

    pub fn draw(&self, d: &mut DrawList) {
        let shirt = self.shirt.unwrap_or(self.seat);
        let beat = self.beat as f32;
        let own = self.seat as f32 * 1.7;
        let step = trig::sin(self.legs * 0.32);
        let over_x = |angle: f32| Turn3::about(vec3(1.0, 0.0, 0.0), angle);
        let over_y = |angle: f32| Turn3::about(vec3(0.0, 1.0, 0.0), angle);
        // Up a little on each step, and from foot to foot; and they breathe.
        let up = step * step * 0.8 + trig::sin(beat * 0.07 + own) * 0.18;
        let sway = over_x(step * 0.07);
        for side in [-1.0f32, 1.0] {
            let swing = step * side;
            let hip = vec3(0.0, side * 2.3, HIP + swing.max(0.0) * 0.9);
            self.solid(d, "leg", hip, over_y(-swing * 0.85));
            let wave = trig::sin(beat * 0.34 + own + side) * 0.22;
            let arm = match self.arms {
                Arms::Swing => over_x(side * 0.3) * over_y(swing * 0.9),
                Arms::Up => over_x(side * (2.75 + wave)),
                Arms::Ahead => Turn3::about_z(-side * 0.16) * over_y(-1.5),
                Arms::Out => over_x(side * (1.5 + wave)),
            };
            let shoulder = vec3(0.2, side * 4.7, SHOULDER + up);
            self.solid(d, ARMS[shirt], shoulder, sway * arm);
        }
        self.solid(d, BODIES[shirt], vec3(0.0, 0.0, up), sway);
        let nod = sway * over_y(trig::sin(beat * 0.05 + own * 2.0) * 0.04);
        let neck = vec3(0.0, 0.0, NECK + up);
        self.solid(d, HEADS[FACES[self.seat]], neck, nod);
        self.solid(d, HATS[self.seat], neck, nod);
    }
}

/// `lit`, from 0 to 1, as the share of the sun a scene with baked light gives.
pub fn sun(lit: f32) -> u16 {
    (lit.clamp(0.0, 1.0) * 256.0) as u16
}

/// `color` under `lit` of light, from 0, night, to 1.
pub fn dimmed(color: Color, lit: f32) -> Color {
    let lit = lit.clamp(0.0, 1.0);
    // Night is blue, and the light is warm.
    let night = [10.0f32, 13.0, 30.0];
    let of = |one: u8, dark: f32, warm: f32| {
        (dark + (f32::from(one) * warm - dark) * lit).clamp(0.0, 255.0) as u8
    };
    Color::rgb(
        of(color.r, night[0], 1.0),
        of(color.g, night[1], 0.9),
        of(color.b, night[2], 0.75),
    )
}

/// The mark under your own feet, flat on the floor.
pub fn ring(d: &mut DrawList, feet: Vec3) {
    d.solid("ring", feet + vec3(0.0, 0.0, 0.4))
        .no_shadow()
        .shine(0.8)
        .tag("ring", 0);
}

/// A straight stick from `a` to `b`: a pole, a club, a rope.
pub fn stick(
    d: &mut DrawList,
    a: Vec3,
    b: Vec3,
    thick: f32,
    color: Color,
    tag: (&'static str, u32),
) {
    let along = b - a;
    let long = along.length();
    if long < 0.01 {
        return;
    }
    d.block((a + b) * 0.5, vec3(long, thick, thick), color)
        .orient(pointing(along))
        .tag(tag.0, tag.1);
}

/// The turn that takes +x to `way`.
pub fn pointing(way: Vec3) -> Turn3 {
    let flat = way.ground().length();
    let heading = if flat > 0.0001 {
        way.ground().angle()
    } else {
        0.0
    };
    let climb = trig::atan2(way.z, flat);
    Turn3::about_z(heading) * Turn3::about(vec3(0.0, 1.0, 0.0), -climb)
}

/// The turn of something upright that leans `tip`: a way along the ground, as
/// long as the angle in radians.
pub fn tipped(tip: Vec2) -> Turn3 {
    let way = tip.normalized();
    if way == Vec2::ZERO {
        return Turn3::NONE;
    }
    Turn3::about(vec3(-way.y, way.x, 0.0), tip.length())
}

/// Where `high` along something upright on `foot` is, when it leans `tip`.
pub fn along(foot: Vec3, tip: Vec2, high: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(tip.length());
    foot + (tip.normalized() * (sin * high)).at_height(cos * high)
}
