//! The players as every round but logrolling draws them: the same blocky
//! figure, turned any way, with arms that do what the round needs.

use engine::prelude::*;

use crate::look::{COLORS, EYES, SKIN, TROUSERS};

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

#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub seat: usize,
    /// Between the feet.
    pub feet: Vec3,
    /// The whole figure's turn. It faces +x with none.
    pub turn: Turn3,
    pub legs: f32,
    pub arms: Arms,
    /// The shirt, when it is not the seat's own color. The hat always is.
    pub shirt: Option<Color>,
    /// How much light falls on it, for a round that lights its own scene, or
    /// None for the scene's light.
    pub lit: Option<f32>,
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
        }
    }

    /// Where a place on the figure is: ahead of it, to its right and up.
    pub fn place(&self, on: Vec3) -> Vec3 {
        self.feet + self.turn.apply(on)
    }

    /// A block that turns with the figure, such as what it holds.
    pub fn part(&self, d: &mut DrawList, on: Vec3, size: Vec3, color: Color) {
        let at = self.place(on);
        match self.lit {
            Some(lit) => d
                .block(at, size, dimmed(color, lit))
                .orient(self.turn)
                .shine(0.75)
                .no_shadow()
                .tag("player", self.seat as u32),
            None => d
                .block(at, size, color)
                .orient(self.turn)
                .tag("player", self.seat as u32),
        }
    }

    pub fn draw(&self, d: &mut DrawList) {
        let hat = COLORS[self.seat].0;
        let shirt = self.shirt.unwrap_or(hat);
        let step = trig::sin(self.legs * 0.32);
        for side in [-1.0f32, 1.0] {
            let swing = step * side;
            self.part(
                d,
                vec3(swing * 3.0, side * 2.2, 2.6 + swing.abs() * 0.6),
                vec3(3.8, 3.2, 5.2),
                TROUSERS,
            );
            let (at, size) = match self.arms {
                Arms::Swing => (vec3(-swing * 2.0, side * 5.6, 10.4), vec3(2.8, 2.4, 6.0)),
                Arms::Up => (vec3(1.0, side * 5.4, 17.0), vec3(2.6, 2.4, 8.0)),
                Arms::Ahead => (vec3(5.0, side * 4.6, 11.5), vec3(8.0, 2.4, 2.6)),
                Arms::Out => (vec3(0.0, side * 8.0, 13.0), vec3(2.6, 7.0, 2.6)),
            };
            self.part(d, at, size, shirt);
        }
        self.part(d, vec3(0.0, 0.0, 9.6), vec3(6.4, 9.0, 9.2), shirt);
        self.part(d, vec3(0.0, 0.0, 17.2), vec3(7.0, 7.4, 6.2), SKIN);
        self.part(d, vec3(3.6, 0.0, 17.6), vec3(0.6, 4.6, 1.6), EYES);
        self.part(d, vec3(0.0, 0.0, 21.2), vec3(7.8, 8.2, 2.4), hat);
    }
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
