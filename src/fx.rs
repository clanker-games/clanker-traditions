//! What flies about for show: splashes, dust, stars, confetti, and those who
//! watch. None of it is in the state: each is worked out from ticks and places
//! the round has, the same every time, and no rule reads any of it.

use engine::prelude::*;
use std::f32::consts::TAU;

const FANS: [&str; 6] = ["fan_0", "fan_1", "fan_2", "fan_3", "fan_4", "fan_5"];
const BITS: [&str; 5] = ["bit_0", "bit_1", "bit_2", "bit_3", "bit_4"];

/// A share from 0 to 1 that looks like chance, the same for the same number.
pub fn chance(of: u32) -> f32 {
    let mixed = of.wrapping_add(1).wrapping_mul(0x9e37_79b9);
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x85eb_ca6b);
    ((mixed ^ (mixed >> 13)) >> 8) as f32 / 16_777_216.0
}

/// Everyone who watches, each at a place and facing a way: they bob now and
/// then, and all jump once it is over.
pub fn crowd(d: &mut DrawList, tick: u32, over: bool, fans: impl Iterator<Item = (Vec3, f32)>) {
    for (one, (at, facing)) in fans.enumerate() {
        let id = one as u32;
        let own = chance(id) * TAU;
        let beat = trig::sin(tick as f32 * if over { 0.24 } else { 0.1 } + own);
        let up = if over {
            beat.abs() * 7.0
        } else {
            (beat - 0.4).max(0.0) * 4.0
        };
        d.solid(FANS[one * 5 % 6], at + vec3(0.0, 0.0, up))
            .turn(facing + trig::sin(tick as f32 * 0.03 + own) * 0.25)
            .scale(0.92 + chance(id + 90) * 0.2)
            .no_shadow()
            .tag("fan", id);
    }
}

/// `many` of one solid thrown up from `at`, `since` ticks ago, that fall back
/// and shrink away over `life` seconds. `out` and `rise` are the most speed.
pub struct Throw {
    pub name: &'static str,
    pub many: u32,
    pub out: f32,
    pub rise: f32,
    pub fall: f32,
    pub size: f32,
    pub life: f32,
}

pub fn thrown(d: &mut DrawList, throw: &Throw, at: Vec3, since: u32, own: u32) {
    let ago = since as f32 * DT;
    if ago >= throw.life {
        return;
    }
    for one in 0..throw.many {
        let id = own * 64 + one;
        let (sin, cos) = trig::sin_cos((one as f32 + chance(id)) / throw.many as f32 * TAU);
        let far = throw.out * (0.4 + 0.6 * chance(id + 7)) * ago;
        let up = throw.rise * (0.55 + 0.45 * chance(id + 13)) * ago - throw.fall * ago * ago;
        let size = throw.size * (0.6 + 0.4 * chance(id + 29)) * (1.0 - ago / throw.life);
        if up < -1.0 || size < 0.05 {
            continue;
        }
        d.solid(throw.name, at + vec3(cos * far, sin * far, up))
            .turn(id as f32)
            .scale(size)
            .no_shadow()
            .tag("fx", id);
    }
}

/// Into the water `since` ticks ago.
pub fn splash(d: &mut DrawList, at: Vec3, since: u32, own: u32) {
    let throw = |many, out, rise, size| Throw {
        name: "drop",
        many,
        out,
        rise,
        fall: 190.0,
        size,
        life: 0.85,
    };
    thrown(d, &throw(12, 52.0, 118.0, 3.4), at, since, own);
    thrown(d, &throw(7, 20.0, 165.0, 4.4), at, since, own + 31);
}

/// Rings that go out on the water from someone who swims there.
pub fn wake(d: &mut DrawList, at: Vec3, tick: u32, own: u32) {
    for ring in 0..2u32 {
        let share = ((tick + ring * 38 + own * 11) % 76) as f32 / 76.0;
        d.solid("wake", vec3(at.x, at.y, at.z + 0.25 - share * 0.6))
            .scale(0.6 + share * 0.75)
            .no_shadow()
            .tag("wake", own * 2 + ring);
    }
}

/// Dust off the ground, `since` ticks ago.
pub fn dust(d: &mut DrawList, at: Vec3, since: u32, own: u32, name: &'static str) {
    let throw = Throw {
        name,
        many: 7,
        out: 34.0,
        rise: 26.0,
        fall: 24.0,
        size: 3.4,
        life: 0.55,
    };
    thrown(d, &throw, at, since, own);
}

/// Puffs behind someone who runs: `vel` is how they go.
pub fn trail(d: &mut DrawList, feet: Vec3, vel: Vec2, tick: u32, own: u32, name: &'static str) {
    let speed = vel.length();
    if speed < 40.0 {
        return;
    }
    for puff in 0..3u32 {
        let age = ((tick + puff * 8 + own * 5) % 24) as f32 / 24.0;
        let side = chance(own * 9 + puff + (tick + puff * 8 + own * 5) / 24) - 0.5;
        let back = vel * (-age * 0.3) + vec2(-vel.y, vel.x) * (side * 0.09);
        let size = 2.5 * (speed / 90.0).min(1.3) * (1.0 - age) * (0.4 + age);
        d.solid(name, feet + back.at_height(1.0 + age * 5.0))
            .turn(age * 3.0)
            .scale(size.max(0.05))
            .no_shadow()
            .tag("fx", own * 64 + puff);
    }
}

/// Stars round the head of someone who is stunned.
pub fn stars(d: &mut DrawList, head: Vec3, tick: u32, own: u32) {
    for star in 0..3u32 {
        let (sin, cos) = trig::sin_cos(tick as f32 * 0.16 + star as f32 * TAU / 3.0);
        let at = head
            + vec3(
                cos * 8.5,
                sin * 8.5,
                trig::sin(tick as f32 * 0.2 + star as f32),
            );
        d.solid("star", at)
            .orient(Turn3::about_z(tick as f32 * 0.1) * Turn3::about(vec3(1.0, 0.0, 0.0), 0.7))
            .no_shadow()
            .tag("fx", own * 64 + star);
    }
}

/// Paper that comes down over `at` for as long as a go is over, `wide` to
/// each side.
pub fn confetti(d: &mut DrawList, since: u32, at: Vec3, wide: f32) {
    for bit in 0..70u32 {
        let start = chance(bit) * 90.0;
        let ago = since as f32 - start;
        if ago < 0.0 {
            continue;
        }
        let life = 190.0;
        let turn = (ago / life) as u32;
        let share = ago / life - turn as f32;
        if ago > life * 4.0 {
            continue;
        }
        let id = bit + turn * 70;
        let across = (chance(id + 300) * 2.0 - 1.0) * wide;
        let deep = (chance(id + 700) * 2.0 - 1.0) * wide * 0.5;
        let sway = trig::sin(ago * 0.07 + bit as f32) * 7.0;
        let up = 95.0 * (1.0 - share) - 30.0;
        d.solid(BITS[bit as usize % 5], at + vec3(across + sway, deep, up))
            .orient(
                Turn3::about_z(ago * 0.05 + bit as f32)
                    * Turn3::about(vec3(1.0, 0.0, 0.0), ago * 0.13 + bit as f32),
            )
            .scale(1.25 * (1.0 - share * share * share))
            .no_shadow()
            .tag("confetti", bit);
    }
}
