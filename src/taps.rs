//! A finger on the picture. The engine draws a controller for a phone, with a
//! d-pad and the buttons in the bars beside the game (A152, A157 of the
//! engine), and that alone plays every round. What a finger does on the picture
//! itself, or a click of the mouse, is here, so that a thumb need not look for
//! a small button:
//!
//! - in a round, the whole right half of the picture is `a`, the round's main
//!   move. The left half does nothing, so the thumb on the d-pad may stray.
//! - in the clog race, whose two buttons are pressed in turn, each half is a
//!   foot, so that two thumbs do what one on a d-pad could not.
//! - once you are out or the go is over, the two buttons `hud` draws take it.
//!
//! The engine gives a game one tap at a time, a second finger taking it from
//! the first. A finger on the d-pad or a button is no tap, so one can run and
//! leap at once.

use engine::prelude::*;

use crate::CANVAS_SIZE;
use crate::hud::{AGAIN, ROUNDS};
use crate::rounds::Round;

/// Where a finger that touches down this step is.
pub fn began(input: &Input, prev: &Input) -> Option<Vec2> {
    if prev.mouse_left { None } else { down(input) }
}

fn down(input: &Input) -> Option<Vec2> {
    let (x, y) = input.pointer.filter(|_| input.mouse_left)?;
    Some(vec2(x as f32, y as f32))
}

/// `input` with what a finger on the picture holds in `round` added to it.
pub fn held(input: &Input, prev: &Input, round: &Round) -> Input {
    let mut out = *input;
    let Some(at) = down(input) else {
        return out;
    };
    if round.offer().is_some() {
        // A press of its own, never a thumb that was down as the go ended.
        if let Some(at) = began(input, prev) {
            out.a |= AGAIN.contains(at);
            out.start |= ROUNDS.contains(at) && round.settled();
        }
        return out;
    }
    let right = at.x >= CANVAS_SIZE.0 as f32 / 2.0;
    match round {
        // Running is all there is to it.
        Round::Logrolling(_) => {}
        Round::ClogRace(_) if right => out.right = true,
        Round::ClogRace(_) => out.left = true,
        _ => out.a |= right,
    }
    out
}

/// Whether the pointer is a mouse, which gets a cursor, and no finger: a mouse
/// is seen to move with no button down, and a finger comes down somewhere else
/// than the last one was.
pub fn is_mouse(was: bool, input: &Input, prev: &Input) -> bool {
    let (Some(now), Some(then)) = (input.pointer, prev.pointer) else {
        return was && input.pointer.is_some();
    };
    let went = (now.0 - then.0).abs().max((now.1 - then.1).abs());
    match (prev.mouse_left, input.mouse_left) {
        (false, false) if went > 0 => true,
        (false, true) if went > 24 => false,
        _ => was,
    }
}
