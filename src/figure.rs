//! The players as every round has them: painted wooden toys in pieces, from
//! `art/people.py`, that move on the engine's people (A210).
//!
//! A round says how a player stands, a [`Stance`], from what its rules have.
//! [`Body`], in the state, follows it a step at a time and tells the rules
//! nothing: the engine's `Person` has the steps, the boots that stay where they
//! come down and the way from one pose to the next. [`Toy`] is the pieces where
//! they are drawn.
//!
//! What is the toys' own: they patter and waddle, all in one piece from the hips
//! up; no elbow or knee bends; the pegs they have for legs slide in the body, so
//! a boot reaches where it stands; and they fall over stiff and rock back up.

use std::f32::consts::{PI, TAU};

use engine::people::{Build, Frame, Hold, Joints, Person, Pose, Stand, Step, Walk, turn_of};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::SEATS;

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

/// How high the neck of one who stands is, where the head sits, and how far the
/// middle of a mitten is from its shoulder.
pub const NECK: f32 = 11.9;
const ARM: f32 = 5.9;
/// How far a peg comes out: the most an ankle is from its hip.
const PEG: f32 = 9.0;
/// How high the hips of one who stands are, and how much that is lower than the
/// engine has them, whose legs are straight as they stand, in lengths of a leg.
const HIPS: f32 = 6.33;
const LOW: f32 = (PEG * 0.985 + BUILD.ankle - HIPS) / PEG;
/// The lowest they go, with the hem of the body on the ground.
const LOWEST: f32 = 3.3;

/// The toys as the engine measures them. The meshes are drawn to it. A leg is as
/// long as its peg comes out, so to the engine a toy stands with its knees bent:
/// its boots reach far, and its hips need not come down for them.
pub const BUILD: Build = Build {
    thigh: PEG / 2.0,
    shin: PEG / 2.0,
    ankle: 1.5,
    toe: 3.0,
    heel: 1.9,
    upper_arm: ARM / 2.0,
    forearm: ARM / 2.0,
    spine: NECK - HIPS,
    head: 5.4,
    hip_out: 2.3,
    shoulder_out: 4.7,
    shoulder_down: 0.7,
};

/// How a toy goes: short quick steps with flat boots, its weight thrown from
/// side to side, and the whole body turned after the leg that is ahead, since
/// it has no waist. The engine turns the shoulders against the hips, so less
/// than 0 has them go together.
pub const WALK: Walk = Walk {
    slow: Step {
        stride: 1.63,
        down: 0.42,
        ahead: 0.5,
        wide: 0.256,
        turnout: 0.14,
        lift: 0.16,
        lift_at: 0.45,
        round: 0.044,
        kick: 0.3,
        heel: -0.12,
        push: 0.22,
        knees_out: 0.0,
        low: LOW,
        bounce: -0.027,
        sway: 0.11,
        drop: 0.0,
        hips_turn: 0.16,
        chest_turn: -0.16,
        lean: 0.05,
        nod: 0.0,
        arms: 0.0,
        arm_swing: 0.6,
        arm_out: 0.34,
        elbow: 0.0,
        elbow_swing: 0.0,
        hands_in: 0.0,
    },
    fast: Step {
        stride: 2.34,
        down: 0.29,
        ahead: 0.5,
        wide: 0.23,
        turnout: 0.08,
        lift: 0.24,
        lift_at: 0.42,
        round: 0.054,
        kick: 0.55,
        heel: -0.1,
        push: 0.35,
        knees_out: 0.0,
        low: LOW,
        bounce: 0.05,
        sway: 0.092,
        drop: 0.0,
        hips_turn: 0.2,
        chest_turn: -0.2,
        lean: 0.14,
        nod: 0.0,
        arms: 0.05,
        arm_swing: 0.95,
        arm_out: 0.42,
        elbow: 0.0,
        elbow_swing: 0.0,
        hands_in: 0.0,
    },
    walks: 3.8,
    runs: 8.7,
    stand: Stand {
        wide: 0.256,
        apart: 0.0,
        turnout: 0.16,
        low: LOW,
        lean: 0.0,
        nod: 0.0,
        arms: 0.0,
        arm_out: 0.3,
        elbow: 0.0,
        breath: 2.0,
        breaths: 40.0,
        shift: 0.033,
        looks: 0.35,
    },
    still: 0.33,
    turns: 0.4,
    gives: 0.0,
};
/// How much of the way to its speed a body comes in a step, and how far it
/// leans for each unit a second gained in a second, at most so far.
const GATHERS: f32 = 0.35;
const LEANS: f32 = 0.0004;
const LEANS_MOST: f32 = 0.24;
/// Farther than this in a step it was put there, and did not go; and so much
/// farther than in the one before is a jump, which is seen to take a few.
const PUT: f32 = 30.0;
const JUMP: f32 = 4.0;
/// The steps it takes to fall over, and how far back it then lies: on its head.
const FALLS: f32 = 13.0;
pub const FLAT: f32 = 1.24;
/// How far ahead of between its boots a toy has the pole it climbs.
pub const POLE: f32 = 6.4;
/// Its middle, about which it tumbles.
const MIDDLE: Vec3 = vec3(0.0, 0.0, 9.0);

/// What the arms are doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arms {
    /// As the move has them: they swing with the legs, hold the pole, paddle.
    Own,
    /// Straight up: holding on, or waving.
    Up,
    /// Out in front: on a sled, or on someone's back.
    Ahead,
    /// Out to the sides.
    Out,
    /// Each, the left one first, `raised` ahead from hanging and `out` to its
    /// side, in radians: what a hand holds goes with it.
    Aim([(f32, f32); 2]),
}

/// What a player is doing, as the rules have it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// Stands, walks or runs, by how far its feet go.
    Goes,
    /// Off the ground.
    Flies,
    /// Jumps on the spot, so high now, which is in its `feet` too.
    Hops {
        up: f32,
    },
    /// Goes up a pole that is `POLE` ahead of it, so far up now, or kicks from
    /// it.
    Climbs {
        high: f32,
        kicks: bool,
    },
    Swims,
    /// Lies back, feet first, on a sled whose top is so high over its `feet`: how far it leans to
    /// its right, how much it is shaken, from 0 to 1, and how far the sled is
    /// off the ground.
    Rides {
        top: f32,
        lean: f32,
        shake: f32,
        up: f32,
    },
    /// Sits on the ground.
    Sits,
    /// Its boots are strapped down, the soles at these places of the scene.
    Strapped {
        soles: [Vec3; 2],
    },
    /// Struck, and rocked `lean` radians ahead on its boots, or back, for so
    /// many more steps.
    Reels {
        lean: f32,
        left: u32,
    },
    /// Flat on its back for so many more steps, and then up.
    Lies {
        left: u32,
    },
    /// Head over heels along the ground, as far round as it goes.
    Rolls,
    /// Turned so far ahead about its middle.
    Tumbles {
        angle: f32,
    },
}

/// What a body stands on, and is seen from: its steps are taken on level ground
/// that goes with this.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    /// The scene's own.
    Level,
    /// A floor that is moved and tilted: where its own 0 is, and its turn.
    Board { at: Vec3, turn: Turn3 },
    /// The bark of a log `radius` round along x, laid out flat: y is how far it
    /// has been run over. `at` is where the body is in the scene, and `angle`
    /// how far round from the top the bark under it is.
    Bark {
        at: Vec3,
        run: f32,
        angle: f32,
        radius: f32,
    },
}

/// How a player stands now: what the rules of a round have of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    pub seat: usize,
    /// Between the feet, on `ground`.
    pub feet: Vec3,
    pub heading: f32,
    pub ground: Ground,
    /// How it is turned over its feet, for one who is not upright.
    pub tilt: Turn3,
    pub doing: Doing,
    pub arms: Arms,
    /// How far it leans ahead from the hips, on its feet.
    pub lean: f32,
    /// A count of ticks, by which it waves.
    pub beat: u32,
    /// The shirt, when it is not the seat's own. The hat always is.
    pub shirt: Option<usize>,
    /// How much light falls on it, for a round that lights its own scene, or
    /// None for the scene's light.
    pub lit: Option<f32>,
    /// What the pieces are tagged.
    pub tag: &'static str,
}

impl Stance {
    pub fn new(seat: usize, feet: Vec3, heading: f32) -> Stance {
        Stance {
            seat,
            feet,
            heading,
            ground: Ground::Level,
            tilt: Turn3::NONE,
            doing: Doing::Goes,
            arms: Arms::Own,
            lean: 0.0,
            beat: 0,
            shirt: None,
            lit: None,
            tag: "player",
        }
    }

    /// Jumps for joy, both arms in the air.
    pub fn cheer(&mut self, tick: u32) {
        let up = trig::sin(tick as f32 * 0.17 + self.seat as f32).abs() * 6.0;
        self.feet.z += up;
        self.doing = Doing::Hops { up };
        self.arms = Arms::Up;
        self.beat = tick;
    }

    fn frame(&self, heading: f32) -> Frame {
        let level = Frame::level(self.feet, heading);
        if self.tilt == Turn3::NONE {
            level
        } else {
            level.turned(self.tilt)
        }
    }

    /// The body as it is to be held in this step, between feet at `feet`, turned
    /// `turn` ahead by its own move.
    fn hold(&self, person: &Person, feet: Vec3, turn: f32) -> Hold {
        let leg = BUILD.leg();
        let beat = self.beat as f32;
        let own = self.seat as f32 * 1.7;
        let frame = Frame {
            at: feet,
            ..self.frame(person.heading)
        };
        let free = |move_: u32, pose: Pose| Hold::new(move_, pose).in_frame(frame);
        // Upright on its pegs, as it is cut.
        let mut cut = Pose::trunk(&BUILD, vec3(0.0, 0.0, HIPS), 0.0, 0.0);
        for (side, sign) in SIDES.into_iter().enumerate() {
            cut.step(&BUILD, side, vec3(0.0, sign * BUILD.hip_out, 0.0), 0.0, 0.1);
        }
        let mut hold = match self.doing {
            Doing::Goes => {
                let mut hold = WALK.hold(&BUILD, person);
                let stands = hold.key == Hold::STANDS;
                hold.key = if stands { 1 } else { 2 };
                let speed = (person.speed() / (WALK.walks * leg)).min(1.0);
                // The head is on a spring: it comes after the body.
                let wave = |at: f32| trig::sin(TAU * at) * speed;
                let nod = wave(person.phase * 2.0 + 0.1) * 0.06 - person.tip.x * 0.8;
                let rock = wave(person.phase - 0.05) * 0.13 - person.tip.y * 0.8;
                hold.pose.crown = hold.pose.crown + vec3(nod, rock, 0.0);
                hold.pose.look(nod * 0.6, 0.0);
                if self.lean != 0.0 {
                    bow(&mut hold.pose, self.lean);
                }
                hold
            }
            Doing::Flies => {
                let mut pose = cut;
                for (side, sign) in SIDES.into_iter().enumerate() {
                    let kick = trig::sin(beat * 0.3 + own + side as f32 * PI) * 1.7;
                    pose.step(&BUILD, side, vec3(kick, sign * 2.7, 0.3), 0.35, 0.2);
                }
                free(3, pose)
            }
            Doing::Hops { up } => {
                let mut pose = cut;
                // Down into its boots, and its legs hang as it goes up.
                let low = (1.0 - up * 0.7).max(0.0) * 1.3;
                pose.shift(vec3(0.0, 0.0, -low));
                let hang = (up * 0.15).min(0.6);
                for (side, sign) in SIDES.into_iter().enumerate() {
                    pose.step(&BUILD, side, vec3(0.0, sign * 2.6, -hang), hang * 0.5, 0.15);
                }
                free(4, pose)
            }
            Doing::Climbs { high, kicks } => {
                // A hand holds on while the body goes up past it, and then goes
                // up over the other; a boot does the same, half way between.
                const REACH: f32 = 5.4;
                let grips = |at: f32| {
                    let part = at.rem_euclid(1.0);
                    if part < 0.6 {
                        REACH * (0.5 - part / 0.6)
                    } else {
                        let part = (part - 0.6) / 0.4;
                        REACH * (part * part * (3.0 - 2.0 * part) - 0.5)
                    }
                };
                let at = high / (REACH / 0.6);
                let mut pose = cut;
                let aside = trig::sin(at * TAU) * 0.09;
                pose.neck.y += aside * BUILD.spine;
                pose.crown.y -= aside;
                for (side, sign) in SIDES.into_iter().enumerate() {
                    let half = side as f32 * 0.5;
                    let hand = vec3(POLE, sign * 1.7, 13.2 + grips(at + half));
                    pose.reach(side, hand, vec3(0.0, sign, 0.0));
                    let z = 2.6 + grips(at + half + 0.25) * 0.6;
                    pose.ankles[side] = vec3(POLE - 2.2, sign * 3.4, z);
                    pose.feet[side] = vec3(0.86, -sign * 0.3, 0.42);
                    if kicks {
                        pose.ankles[side] = vec3(-1.5, sign * 7.0, 2.8);
                    }
                }
                free(if kicks { 14 } else { 5 }, pose).over(5)
            }
            Doing::Swims => {
                let mut pose = cut;
                bow(&mut pose, 0.22);
                for (side, sign) in SIDES.into_iter().enumerate() {
                    let stroke = trig::sin(beat * 0.16 + own + side as f32 * PI);
                    pose.arm(&BUILD, side, 1.45 + stroke * 0.75, 0.55, 0.0, 0.0);
                    pose.ankles[side] = vec3(-1.0 + stroke * 2.0, sign * 2.6, 1.5);
                    pose.feet[side] = vec3(0.7, 0.0, -0.7);
                }
                free(6, pose)
            }
            Doing::Rides {
                top,
                lean,
                shake,
                up,
            } => {
                let bump = trig::sin(beat * 1.1 + own) * shake;
                let lift = (up * 0.12).min(1.6);
                let hips = vec3(-1.0, 0.0, top + 3.4 + lift + bump.abs() * 0.5);
                let mut pose =
                    Pose::trunk(&BUILD, hips, -1.02 - bump * 0.12, lean * 0.35 + bump * 0.1);
                // It looks where it goes.
                pose.look(0.1, lean * 0.3);
                pose.crown.y -= lean * 0.25;
                for (side, sign) in SIDES.into_iter().enumerate() {
                    let kick = lift * 0.8 + bump * sign * 0.8;
                    pose.ankles[side] = vec3(5.0, sign * (2.7 + lift * 0.4), top + 1.8 + kick);
                    pose.feet[side] = vec3(0.35, sign * 0.12, 0.93);
                    // Out for balance, the more the worse it is.
                    let wild = trig::sin(beat * 0.5 + own + side as f32 * 2.0);
                    let raised = 0.25 + lift * 0.4 + wild * (0.06 + shake * 0.8);
                    let out = 1.1 + lift * 0.3 + sign * lean * 0.45 + wild * shake * 0.3;
                    pose.arm(&BUILD, side, raised, out, 0.0, 0.0);
                }
                free(7, pose).over(12)
            }
            Doing::Sits => {
                let round = beat * 0.07 + own;
                let (sin, cos) = trig::sin_cos(round);
                let mut pose =
                    Pose::trunk(&BUILD, vec3(-3.0, 0.0, 3.1), 0.08 + cos * 0.05, sin * 0.06);
                pose.crown = pose.crown + vec3(cos * 0.14, sin * 0.14, 0.0);
                for (side, sign) in SIDES.into_iter().enumerate() {
                    pose.ankles[side] = vec3(3.0, sign * 3.2, 1.9);
                    pose.feet[side] = vec3(0.3, sign * 0.25, 0.92);
                    pose.arm(&BUILD, side, 0.35, 0.45, 0.0, 0.0);
                }
                free(8, pose).over(16)
            }
            Doing::Strapped { soles } => {
                let mut pose = cut;
                let own = person.time * 2.6 + own;
                pose.crown = pose.crown + vec3(trig::sin(own) * 0.05, 0.0, 0.0);
                for (side, sole) in soles.into_iter().enumerate() {
                    pose.ankles[side] = frame.place_in(sole + vec3(0.0, 0.0, BUILD.ankle));
                    pose.feet[side] = frame.way_in(vec3(1.0, 0.0, 0.0));
                }
                free(9, pose)
            }
            Doing::Reels { lean, .. } => {
                let mut pose = cut;
                // The head is left behind, and comes after.
                pose.crown.x += (lean * 0.8 - turn) * 0.4;
                free(10, pose).in_frame(rocked(frame, turn)).over(4)
            }
            Doing::Lies { .. } => {
                let mut pose = cut;
                // Its legs are thrown up as its head comes down.
                let legs = turn * -1.4;
                for (side, sign) in SIDES.into_iter().enumerate() {
                    pose.step(&BUILD, side, vec3(legs, sign * 2.7, 0.0), 0.0, 0.2);
                }
                free(11, pose).in_frame(rocked(frame, turn)).over(4)
            }
            Doing::Rolls => {
                let mut pose = cut;
                for (side, sign) in SIDES.into_iter().enumerate() {
                    let split = trig::sin(turn + side as f32 * PI) * 1.2;
                    pose.step(&BUILD, side, vec3(split, sign * 3.1, 0.0), 0.0, 0.3);
                }
                // Lower as it lies across than on its boots or its head.
                let low = (trig::cos(turn).abs() - 1.0) * 3.5;
                let mut over = turned(frame, MIDDLE, turn);
                over.at = over.at + frame.way(vec3(0.0, 0.0, low));
                free(13, pose).in_frame(over).over(6)
            }
            Doing::Tumbles { angle } => {
                let mut pose = cut;
                for (side, sign) in SIDES.into_iter().enumerate() {
                    let split = trig::sin(angle + side as f32 * PI) * 1.2;
                    pose.step(&BUILD, side, vec3(split, sign * 3.1, 0.0), 0.0, 0.3);
                }
                free(12, pose)
                    .in_frame(turned(frame, MIDDLE, angle))
                    .over(6)
            }
        };
        self.set_arms(&mut hold);
        hold
    }

    /// Puts the arms as they are asked for, under a number of their own, so that
    /// they too go from one way to the next.
    fn set_arms(&self, hold: &mut Hold) {
        let beat = self.beat as f32;
        let own = self.seat as f32 * 1.7;
        let kind = kind(self.arms);
        hold.key += kind * KINDS;
        if kind > 0 {
            hold.over = hold.over.min(6);
        }
        for (side, sign) in SIDES.into_iter().enumerate() {
            let wave = trig::sin(beat * 0.34 + own + sign) * 0.22;
            let (raised, out) = match self.arms {
                Arms::Own => continue,
                Arms::Up => (0.0, 2.75 + wave),
                Arms::Ahead => (1.5, -0.16),
                Arms::Out => (0.0, 1.5 + wave),
                Arms::Aim(two) => two[side],
            };
            hold.pose.arm(&BUILD, side, raised, out, 0.0, 0.0);
        }
    }
}

/// More than there are moves: a hold's number is its move's, and this many for
/// each way of the arms.
const KINDS: u32 = 16;

fn kind(arms: Arms) -> u32 {
    match arms {
        Arms::Own => 0,
        Arms::Up => 1,
        Arms::Ahead => 2,
        Arms::Out => 3,
        Arms::Aim(_) => 4,
    }
}

/// Bends a body `ahead` from its hips.
fn bow(pose: &mut Pose, ahead: f32) {
    let turn = Turn3::about(vec3(0.0, 1.0, 0.0), ahead);
    let hips = pose.hips;
    let [neck, left, right] =
        [pose.neck, pose.hands[0], pose.hands[1]].map(|at| hips + turn.apply(at - hips));
    (pose.neck, pose.hands) = (neck, [left, right]);
    pose.chest_right = turn.apply(pose.chest_right);
    // The head stays nearer to level.
    let half = Turn3::about(vec3(0.0, 1.0, 0.0), ahead * 0.5);
    (pose.crown, pose.face) = (half.apply(pose.crown), half.apply(pose.face));
}

/// A frame turned `ahead` about the place `on` it.
fn turned(frame: Frame, on: Vec3, ahead: f32) -> Frame {
    let over = frame.turned(Turn3::about(frame.right, ahead));
    Frame {
        at: frame.place(on) - over.way(on),
        ..over
    }
}

/// A frame rocked about the end of the boots that is down.
fn rocked(frame: Frame, ahead: f32) -> Frame {
    let end = if ahead > 0.0 { BUILD.toe } else { -BUILD.heel };
    turned(frame, vec3(end, 0.0, 0.0), ahead)
}

/// The left one of two first: y is to the right.
const SIDES: [f32; 2] = [-1.0, 1.0];

impl Ground {
    /// The kind, by which a body knows that it has come from one to another.
    fn kind(&self) -> u8 {
        match self {
            Ground::Level => 0,
            Ground::Board { .. } => 1,
            Ground::Bark { .. } => 2,
        }
    }

    /// A body on this ground as it is in the scene.
    fn seen(&self, joints: &Joints) -> Joints {
        match *self {
            Ground::Level => *joints,
            Ground::Board { at, turn } => moved(joints, |p| at + turn.apply(p), |v| turn.apply(v)),
            Ground::Bark {
                at,
                run,
                angle,
                radius,
            } => {
                let under = vec3(at.x, run, 0.0);
                let mut seen = moved(joints, |p| at + (p - under), |v| v);
                for side in 0..2 {
                    let (ankle, foot) = (joints.ankles[side], joints.feet[side]);
                    let (sin, cos) = trig::sin_cos(angle + (ankle.y - run) / radius);
                    let high = radius + ankle.z;
                    seen.ankles[side] = vec3(ankle.x, high * sin, high * cos);
                    seen.feet[side] = vec3(
                        foot.x,
                        foot.y * cos + foot.z * sin,
                        foot.z * cos - foot.y * sin,
                    );
                }
                seen
            }
        }
    }

    /// A body in the scene as it is on this ground.
    fn own(&self, joints: &Joints) -> Joints {
        match *self {
            Ground::Level => *joints,
            Ground::Board { at, turn } => {
                let back = turn.inverse();
                moved(joints, |p| back.apply(p - at), |v| back.apply(v))
            }
            Ground::Bark { at, run, .. } => {
                let under = vec3(at.x, run, 0.0);
                moved(joints, |p| under + (p - at), |v| v)
            }
        }
    }
}

fn moved(joints: &Joints, place: impl Fn(Vec3) -> Vec3, way: impl Fn(Vec3) -> Vec3) -> Joints {
    Joints {
        hips: place(joints.hips),
        neck: place(joints.neck),
        hip_right: way(joints.hip_right),
        chest_right: way(joints.chest_right),
        face: way(joints.face),
        crown: way(joints.crown),
        shoulders: joints.shoulders.map(&place),
        elbows: joints.elbows.map(&place),
        wrists: joints.wrists.map(&place),
        hip_joints: joints.hip_joints.map(&place),
        knees: joints.knees.map(&place),
        ankles: joints.ankles.map(&place),
        feet: joints.feet.map(&way),
    }
}

/// A player's body: how it is held, a step after the rules have moved it. It is
/// in the state so that everyone sees the same, and no rule reads it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Body {
    pub person: Person,
    /// What it stood on in the last step, where its feet were by the rules, and
    /// how far they had gone in it.
    ground: Ground,
    was: Vec3,
    went: Vec3,
    /// What is left of a jump the rules made, on to a pole say, which is seen to
    /// take a few steps.
    slip: Vec3,
    /// How far ahead it is turned by a move of its own, and the steps since that
    /// began.
    turn: f32,
    turns: u32,
    /// Where the arms are aimed, on their way to where a stance has them.
    aim: [(f32, f32); 2],
}

impl Body {
    /// One who has stood so for a while.
    pub fn new(stance: &Stance) -> Body {
        let mut person = Person::new(&BUILD, &WALK, stance.feet, stance.heading);
        // Each breathes in its own time.
        person.time = stance.seat as f32 * 1.7;
        let hold = stance.hold(&person, stance.feet, 0.0);
        person.hold(&BUILD, &Hold { over: 0, ..hold }, |_| Some(stance.feet.z));
        let aim = match stance.arms {
            Arms::Aim(aim) => aim,
            _ => [(1.0, 0.0); 2],
        };
        Body {
            person,
            ground: stance.ground,
            was: stance.feet,
            went: Vec3::ZERO,
            slip: Vec3::ZERO,
            turn: 0.0,
            turns: 0,
            aim,
        }
    }

    /// Where an arm is aimed now, the left one 0: `raised` and `out`, as in
    /// [`Arms::Aim`].
    pub fn aim(&self, side: usize) -> (f32, f32) {
        self.aim[side]
    }

    /// Turns on by a step of the move a stance is in.
    fn turn(&mut self, stance: &Stance) {
        let to = match stance.doing {
            Doing::Rolls => {
                self.turn += self.went.length() / 9.0;
                // It comes to rest on its seat.
                let slow = (1.0 - self.went.length() * 1.2).max(0.0);
                let whole = (self.turn / TAU).round() * TAU;
                self.turn += (whole - self.turn) * slow * 0.12;
                return;
            }
            Doing::Reels { lean, left } => {
                self.turns += 1;
                let rocks = 0.85 + trig::sin(self.turns as f32 * 0.42) * 0.25;
                lean * rocks * (left as f32 / 9.0).min(1.0)
            }
            Doing::Lies { left } => {
                self.turns += 1;
                let since = self.turns as f32;
                // Over like a board, a knock on the ground, and another.
                let falls = (since / FALLS).min(1.0);
                let after = (since - FALLS).max(0.0);
                let bounce = trig::sin(after * 0.36).abs() * (0.26 - after * 0.012).max(0.0);
                let up = (left as f32 / 16.0).min(1.0);
                let up = up * up * (3.0 - 2.0 * up);
                (bounce - FLAT * falls * falls) * up
            }
            _ => {
                (self.turn, self.turns) = (0.0, 0);
                return;
            }
        };
        self.turn += (to - self.turn).clamp(-0.24, 0.24);
    }

    /// Goes on by a step.
    pub fn step(&mut self, stance: &Stance) {
        let person = &mut self.person;
        if self.ground.kind() != stance.ground.kind() {
            // Held as it is, and from here on seen from the other ground.
            let seen = self.ground.seen(&person.joints(&BUILD));
            person.lies_as(&stance.ground.own(&seen));
            (person.feet, person.heading) = (stance.feet, stance.heading);
            (self.slip, self.went) = (Vec3::ZERO, Vec3::ZERO);
        } else if (stance.feet - self.was).length() > PUT {
            person.put(stance.feet, stance.heading);
            (self.slip, self.went) = (Vec3::ZERO, Vec3::ZERO);
        } else {
            let went = stance.feet - self.was;
            if went.length() > self.went.length() + JUMP {
                self.slip = self.slip + self.went - went;
            } else {
                self.went = went;
            }
            self.slip = self.slip * 0.8;
        }
        (self.ground, self.was) = (stance.ground, stance.feet);
        self.turn(stance);
        if let Arms::Aim(aim) = stance.arms {
            for (is, to) in self.aim.iter_mut().zip(aim) {
                is.0 += (to.0 - is.0) * 0.5;
                is.1 += (to.1 - is.1) * 0.5;
            }
        }
        let feet = stance.feet + self.slip;
        let person = &mut self.person;
        // The engine lets a body gather speed by its legs, and these are short:
        // how it does, and how it leans for it, is the toys' own.
        let vel = (feet - person.feet).ground() * (1.0 / DT);
        let ahead = Vec2::from_angle(person.heading);
        let to = vec2(vel.dot(ahead), vel.dot(ahead.perpendicular()));
        let gain = (to - person.go) * GATHERS;
        let push = gain * (LEANS / DT);
        let push = if push.length() > LEANS_MOST {
            push.normalized() * LEANS_MOST
        } else {
            push
        };
        let on_feet = matches!(stance.doing, Doing::Goes);
        let tip = person.tip + (if on_feet { push } else { Vec2::ZERO } - person.tip) * 0.16;
        let go = person.go + gain;
        person.go = go;
        person.goes(&BUILD, &WALK, feet, stance.heading);
        (person.go, person.tip) = (go, tip);
        let mut stance = *stance;
        if let Arms::Aim(aim) = &mut stance.arms {
            *aim = self.aim;
        }
        if on_feet && self.slip.length() > 1.5 {
            // It hops there: out of the water on to a bank, say.
            stance.doing = Doing::Flies;
        }
        let hold = stance.hold(person, feet, self.turn);
        person.hold(&BUILD, &hold, |_| Some(stance.feet.z));
    }

    /// The pieces, to draw.
    pub fn toy(&self, stance: &Stance) -> Toy {
        let (pose, frame) = self.person.shown();
        let mut pose = *pose;
        if stance.doing == Doing::Goes {
            let lift = (LOWEST - pose.hips.z).max(0.0);
            pose.shift(vec3(0.0, 0.0, lift));
        }
        let joints = Joints::of(&BUILD, &pose, frame);
        let mut joints = stance.ground.seen(&joints);
        for (ankle, hip) in joints.ankles.iter_mut().zip(joints.hip_joints) {
            // No boot is so far off that its peg comes out.
            let far = (*ankle - hip).length();
            if far > PEG * 0.96 {
                *ankle = hip + (*ankle - hip) * (PEG * 0.96 / far);
            }
        }
        Toy::of(&joints, stance)
    }

    pub fn draw(&self, d: &mut DrawList, stance: &Stance) -> Toy {
        let toy = self.toy(stance);
        toy.draw(d);
        toy
    }
}

/// A place and a turn of a piece.
pub type Piece = (Vec3, Turn3);

/// The pieces of a toy where they are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toy {
    seat: usize,
    shirt: usize,
    lit: Option<f32>,
    tag: &'static str,
    /// The body, whose own 0 is under it as it stands, and the head and hat on
    /// the neck.
    pub body: Piece,
    pub head: Piece,
    /// Each hangs from its shoulder; its peg goes up from the ankle.
    pub arms: [Piece; 2],
    pub pegs: [Piece; 2],
    pub boots: [Piece; 2],
}

impl Toy {
    fn of(joints: &Joints, stance: &Stance) -> Toy {
        let up = unit(joints.neck - joints.hips);
        let body = turn_of(up, joints.hip_right + joints.chest_right);
        let fore = body.apply(vec3(1.0, 0.0, 0.0));
        let head = turn_of(joints.crown, cross(joints.crown, joints.face));
        let arms = [0, 1].map(|side| {
            let shoulder = joints.shoulders[side];
            let up = unit(shoulder - joints.wrists[side]);
            // An arm straight out has its front ahead, and one straight ahead
            // has its side out.
            let right = joints.chest_right;
            let right = right * (1.0 - up.dot(right).abs()) + cross(up, fore);
            (shoulder, turn_of(up, right))
        });
        let pegs = [0, 1].map(|side| {
            let ankle = joints.ankles[side];
            // To the middle of the body, a little to its side, so that whichever
            // way it goes its end is in there.
            let socket = joints.hips + up * 1.5 + joints.hip_right * (SIDES[side] * 1.3);
            (ankle, turn_of(socket - ankle, joints.hip_right))
        });
        let boots = [0, 1].map(|side| {
            let way = unit(joints.feet[side]);
            let right = unit(joints.hip_right - way * way.dot(joints.hip_right));
            (joints.ankles[side], turn_of(cross(way, right), right))
        });
        Toy {
            seat: stance.seat,
            shirt: stance.shirt.unwrap_or(stance.seat),
            lit: stance.lit,
            tag: stance.tag,
            body: (joints.neck - body.apply(vec3(0.0, 0.0, NECK)), body),
            head: (joints.neck, head),
            arms,
            pegs,
            boots,
        }
    }

    /// The middle of a mitten, the left one 0.
    pub fn hand(&self, side: usize) -> Vec3 {
        let (shoulder, turn) = self.arms[side];
        shoulder + turn.apply(vec3(0.45, 0.0, -ARM))
    }

    /// Over its head, for what goes round there.
    pub fn over(&self) -> Vec3 {
        self.head.0 + self.head.1.apply(vec3(0.0, 0.0, 15.0))
    }

    /// A solid of the assets in the light that the toy is in.
    pub fn solid(&self, d: &mut DrawList, name: &'static str, (at, turn): Piece) {
        let piece = d.solid(name, at).orient(turn);
        match self.lit {
            Some(lit) => piece
                .sun(sun(lit))
                .no_shadow()
                .tag(self.tag, self.seat as u32),
            None => piece.tag(self.tag, self.seat as u32),
        }
    }

    pub fn draw(&self, d: &mut DrawList) {
        for side in 0..2 {
            self.solid(d, "peg", self.pegs[side]);
            self.solid(d, "boot", self.boots[side]);
            self.solid(d, ARMS[self.shirt], self.arms[side]);
        }
        self.solid(d, BODIES[self.shirt], self.body);
        self.solid(d, HEADS[FACES[self.seat]], self.head);
        self.solid(d, HATS[self.seat], self.head);
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    vec3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn unit(v: Vec3) -> Vec3 {
    let long = v.length();
    if long > 1e-4 {
        v * (1.0 / long)
    } else {
        vec3(0.0, 0.0, 1.0)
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
    let night = [18.0f32, 24.0, 58.0];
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
