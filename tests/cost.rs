//! What a step costs: a match over the network steps up to eight frames again
//! in one, and copies the world for each.

#![allow(clippy::disallowed_types)] // A test may read a clock: the game may not.

use std::time::{Duration, Instant};

use engine::prelude::*;
use traditions::rounds::CARDS;
use traditions::{Tuning, World};

#[test]
fn a_step_and_a_copy_are_a_small_share_of_a_frame() {
    for card in &CARDS {
        let start = card.id.to_string();
        let mut world = World::new(
            1,
            Tuning {
                start,
                ..Tuning::default()
            },
        );
        let mut took = Vec::new();
        for _ in 0..HZ * 20 {
            let started = Instant::now();
            let kept = world.clone();
            world.step_with(&[], &mut Vec::new());
            took.push(started.elapsed());
            assert_ne!(kept, world);
        }
        took.sort();
        let (middle, most) = (took[took.len() / 2], took[took.len() * 99 / 100]);
        println!(
            "{}: a step and a copy: {middle:?}, and {most:?} at the 99th of 100",
            card.id
        );
        assert!(
            middle < Duration::from_micros(500),
            "{}: {middle:?}",
            card.id
        );
    }
}
