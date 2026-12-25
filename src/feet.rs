//! How a player walks on something that turns under them.
//!
//! A figure pushed along from outside drags the log the way it goes, by its
//! friction, which is backwards: a person who runs forward on a log turns it
//! back under them. So a step is a pair of forces. One moves the player over
//! the bark, and its opposite, turned down to a share, goes to the log at the
//! foot. The bodies themselves have no friction, so nothing else moves either.

use engine::prelude::*;
use physics::prelude::*;

/// Where a foot meets the log, and how steep the log is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footing {
    pub at: Vec3,
    /// Out of the log, toward the player. Its z is 1 on the top, 0 at the side.
    pub normal: Vec3,
    /// How fast the bark goes by under the foot, toward the camera.
    pub bark: f32,
}

/// What a player asks of their feet this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stride {
    /// Along the log and across it, over the bark, units a second.
    pub along: f32,
    pub across: f32,
    /// The most the feet can push, as a share of the player's weight.
    pub grip: f32,
    /// How much of the push the log feels.
    pub share: f32,
}

/// The footing of figure `id` on `log`, which turns about the x axis through
/// `axle`, or None when the figure is in the air.
pub fn footing(physics: &Physics3, id: u32, log: u32, axle: Vec3) -> Option<Footing> {
    let touch = (physics.touching(id).into_iter()).find(|touch| touch.other == log)?;
    let (figure, turning) = (physics.body(id)?, physics.body(log)?);
    let normal = touch.normal;
    // The figure's lower end is half a ball.
    let ball = figure.pos
        - vec3(
            0.0,
            0.0,
            crate::logrolling::HEIGHT / 2.0 - crate::logrolling::RADIUS,
        );
    let at = ball - normal * crate::logrolling::RADIUS;
    let arm = at - axle;
    let spin = turning.spin.x;
    // The bark's velocity along the slope, which points toward +y at the top.
    let slope = slope(normal);
    let bark = vec3(0.0, -spin * arm.z, spin * arm.y).dot(slope);
    Some(Footing { at, normal, bark })
}

/// The way down the log toward +y, along its bark.
fn slope(normal: Vec3) -> Vec3 {
    vec3(0.0, normal.z, -normal.y)
}

/// Pushes figure `id` over the bark, and the log back under it. Returns how
/// fast the feet are going over the bark, for the way they face.
pub fn stride(
    physics: &mut Physics3,
    id: u32,
    log: u32,
    foot: &Footing,
    want: Stride,
    gravity: f32,
) -> f32 {
    let (Some(figure), Some(mass)) = (physics.body(id), physics.mass(id)) else {
        return 0.0;
    };
    let slope = slope(foot.normal);
    let across = figure.vel.dot(slope) - foot.bark;
    let along = figure.vel.x;
    // What takes the feet to the speed they want in this step, and holds the
    // player against the slope.
    let mut push = vec2(
        (want.along - along) * mass / DT,
        (want.across - across) * mass / DT - mass * gravity * foot.normal.y,
    );
    let most = want.grip * mass * gravity * foot.normal.z.max(0.0);
    let asked = push.length();
    if asked > most {
        push *= most / asked;
    }
    let force = vec3(push.x, 0.0, 0.0) + slope * push.y;
    physics.force(id, force, None);
    physics.force(log, force * -want.share, Some(foot.at));
    across
}
