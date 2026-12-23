//! Logrolling's rules, and what falls among bots come to: how long they last,
//! who wins them, and that the same seed plays the same fall.

use engine::prelude::*;
use traditions::logrolling::{Event, Logrolling, Phase, Standing};
use traditions::logrolling::{LOG_LENGTH, LOG_RADIUS, roller_id};
use traditions::{SEATS, Tuning};

/// The round by itself, without the pick screen around it.
#[derive(Clone, Debug, PartialEq)]
struct World {
    tuning: Tuning,
    round: Logrolling,
}

impl World {
    fn new(seed: u64, tuning: Tuning) -> World {
        let round = Logrolling::new(seed, &tuning);
        World { tuning, round }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_with(&[*input], events);
    }

    fn step_with(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        self.round.step(&self.tuning, inputs, events);
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.round.check()
    }
}

fn held(up: bool, down: bool) -> Input {
    Input {
        up,
        down,
        ..Input::default()
    }
}

/// Steps with bots in every seat until a fall is won, with its events and how
/// many ticks after the drum it took.
fn bots_fall(world: &mut World) -> (Vec<(u32, Event)>, u32) {
    let mut said = Vec::new();
    let mut began = None;
    for tick in 0..HZ * 120 {
        let mut events = Vec::new();
        world.step_with(&[], &mut events);
        world
            .check_invariants()
            .unwrap_or_else(|why| panic!("tick {tick}: {why}"));
        if world.round.phase != Phase::Ready && began.is_none() {
            began = Some(tick);
        }
        said.extend(
            events
                .into_iter()
                .map(|event| (tick - began.unwrap_or(tick), event)),
        );
        if world.round.phase == Phase::Over {
            return (said, tick - began.unwrap_or(tick));
        }
    }
    panic!("nobody won in two minutes");
}

fn rolling(seed: u64) -> World {
    let mut world = World::new(seed, Tuning::default());
    while world.round.phase == Phase::Ready {
        world.step(&Input::default(), &mut Vec::new());
    }
    world
}

#[test]
fn the_same_seed_plays_the_same_fall() {
    let play = || {
        let mut world = World::new(9, Tuning::default());
        let said = bots_fall(&mut world);
        (said, world)
    };
    assert_eq!(play(), play());
}

/// The plan's numbers: nobody is thrown at once, falls end within a minute, and
/// they thin out rather than end in one heap.
#[test]
fn falls_among_bots_last_and_thin_out() {
    let (mut first, mut last, mut heaps) = (Vec::new(), Vec::new(), 0);
    for seed in 1..=12 {
        let mut world = World::new(seed, Tuning::default());
        let (said, over) = bots_fall(&mut world);
        let ins: Vec<u32> = (said.iter())
            .filter_map(|(tick, event)| matches!(event, Event::Splashed { .. }).then_some(*tick))
            .collect();
        assert!(ins.len() >= SEATS - 1, "seed {seed}: {} went in", ins.len());
        heaps += u32::from(ins[ins.len() - 1] - ins[0] < HZ * 2);
        first.push(ins[0] as f32 / HZ as f32);
        last.push(over as f32 / HZ as f32);
    }
    first.sort_by(f32::total_cmp);
    last.sort_by(f32::total_cmp);
    println!("first in {first:.1?}\nover {last:.1?}\nheaps {heaps}");
    let middle = |of: &[f32]| of[of.len() / 2];
    assert!(
        first[0] > 3.0,
        "someone was in {} s after the drum",
        first[0]
    );
    assert!((8.0..40.0).contains(&middle(&first)), "first in: {first:?}");
    assert!((15.0..60.0).contains(&middle(&last)), "over: {last:?}");
    assert!(heaps <= 3, "{heaps} of 12 falls ended in one heap");
}

/// Skill counts: over many falls the better bots are dry longer.
#[test]
fn the_better_half_of_the_bots_wins_more() {
    let (mut better, mut falls) = (0, 0);
    let mut by_seat = [0; SEATS];
    for seed in 20..60 {
        let mut world = World::new(seed, Tuning::default());
        for (seat, bot) in world.round.bots.iter_mut().enumerate() {
            bot.skill = seat as f32 / (SEATS - 1) as f32;
        }
        bots_fall(&mut world);
        falls += 1;
        by_seat[world.round.winners[0]] += 1;
        better += u32::from(world.round.winners.iter().all(|&seat| seat >= SEATS / 2));
    }
    println!("the better half won {better} of {falls}, by seat {by_seat:?}");
    assert!(
        better * 3 >= falls * 2,
        "the better half won {better} of {falls}"
    );
}

/// Standing still is not a way to win.
#[test]
fn a_player_who_never_moves_goes_in_and_never_wins() {
    for seed in 1..=5 {
        let mut world = rolling(seed);
        for _ in 0..HZ * 60 {
            world.step(&Input::default(), &mut Vec::new());
            if !world.round.rollers[0].is_dry() {
                break;
            }
        }
        assert!(
            !world.round.rollers[0].is_dry(),
            "seed {seed}: dry after a minute of standing"
        );
        assert_ne!(
            world.round.dry(),
            0,
            "seed {seed}: the bots were all in first"
        );
    }
}

/// The arrows alone are enough to win: a player who sees the log a fifth of a
/// second late, and only runs back to its top, takes a fair share of falls.
#[test]
fn a_person_s_buttons_can_win() {
    let (mut won, falls) = (0, 16);
    for seed in 40..40 + falls {
        let mut world = rolling(seed);
        let mut seen = vec![0.0f32; 12];
        while world.round.phase != Phase::Over && world.round.rollers[0].is_dry() {
            let vel = world
                .round
                .physics
                .body(roller_id(0))
                .map_or(0.0, |body| body.vel.y);
            seen.push(world.round.rollers[0].pos.y + 0.2 * vel);
            let y = seen[seen.len() - 12];
            world.step(&held(y > 3.0, y < -3.0), &mut Vec::new());
        }
        won += u32::from(world.round.winners.contains(&0));
    }
    println!("a steady player won {won} of {falls}");
    assert!((2..=14).contains(&won), "{won} of {falls}");
}

/// Up runs away from the camera and turns the log back under the feet, toward
/// it: the way a person on a log does it, and not the way friction alone would.
#[test]
fn running_goes_the_way_held_and_turns_the_log_the_other_way() {
    for (input, way) in [(held(true, false), -1.0), (held(false, true), 1.0)] {
        let mut tuning = Tuning::default();
        // A still river, one player, and a log light enough to answer them.
        (tuning.river.slow, tuning.river.fast, tuning.river.pull) = (0.0, 0.0, 0.0);
        tuning.log.weight = 6.0;
        let mut world = World::new(1, tuning);
        for seat in 1..SEATS {
            world.round.physics.remove(roller_id(seat));
            world.round.rollers[seat].standing = Standing::Wet { since: 0, place: 8 };
        }
        world.round.phase = Phase::Closing;
        for _ in 0..12 {
            world.round.phase_tick = 0;
            world.step(&input, &mut Vec::new());
        }
        let y = world.round.rollers[0].pos.y;
        assert!(y * way > 1.0, "held {way}, went {y}");
        assert!(
            world.round.spin() * way < -0.5,
            "held {way}, the bark went {}",
            world.round.spin()
        );
    }
}

#[test]
fn walking_off_the_end_of_the_log_is_a_fall() {
    let mut world = rolling(3);
    let mut slipped = false;
    for _ in 0..HZ * 8 {
        let mut events = Vec::new();
        // Keeps to the top by hand, and walks right.
        let y = world.round.rollers[0].pos.y;
        let input = Input {
            right: true,
            up: y > 2.0,
            down: y < -2.0,
            ..Input::default()
        };
        world.step(&input, &mut events);
        slipped |= events.contains(&Event::Slipped { seat: 0 });
        if !world.round.rollers[0].is_dry() {
            assert!(slipped);
            assert!(world.round.rollers[0].pos.x > LOG_LENGTH / 2.0);
            return;
        }
    }
    panic!("still on the log at {:?}", world.round.rollers[0].pos);
}

/// Half a second's warning before every change of the river, and none for a
/// change that does not come.
#[test]
fn the_river_warns_before_it_turns() {
    let mut turns = 0;
    for seed in 1..=4 {
        let mut world = rolling(seed);
        let mut warned = None;
        for tick in 0..HZ * 25 {
            let (way, phase) = (world.round.river.way, world.round.phase);
            let mut events = Vec::new();
            world.step_with(&[], &mut events);
            if phase != Phase::Rolling || world.round.phase != Phase::Rolling {
                break;
            }
            if world.round.river.way != way {
                assert_eq!(warned, Some(tick - HZ / 2), "seed {seed}, tick {tick}");
                (warned, turns) = (None, turns + 1);
            }
            if events
                .iter()
                .any(|event| matches!(event, Event::SwapComing { .. }))
            {
                assert_eq!(warned, None, "seed {seed}, tick {tick}: warned twice");
                warned = Some(tick);
            }
        }
    }
    assert!(turns >= 4, "the river turned {turns} times");
}

#[test]
fn a_fall_follows_a_fall_and_the_wins_are_kept() {
    let mut world = World::new(5, Tuning::default());
    for fall in 1..=3 {
        assert_eq!(world.round.fall, fall);
        bots_fall(&mut world);
        assert!(world.round.wins.iter().sum::<u32>() >= fall);
        while world.round.phase == Phase::Over {
            world.step_with(&[], &mut Vec::new());
        }
        assert_eq!(world.round.dry(), SEATS);
    }
}

/// Fallen, a person starts the next fall with a press and does not wait.
#[test]
fn a_press_after_falling_in_starts_again() {
    let mut world = rolling(2);
    while world.round.rollers[0].is_dry() {
        world.step(&held(true, false), &mut Vec::new());
        assert!(world.round.tick < HZ * 60);
    }
    for _ in 0..HZ {
        world.step(&Input::default(), &mut Vec::new());
    }
    assert_eq!((world.round.fall, world.round.phase), (1, Phase::Rolling));
    world.step(
        &Input {
            a: true,
            ..Input::default()
        },
        &mut Vec::new(),
    );
    assert_eq!((world.round.fall, world.round.phase), (2, Phase::Ready));
}

/// The last two in on the same step both win.
#[test]
fn going_in_together_is_a_dead_heat() {
    let mut world = rolling(4);
    for seat in 2..SEATS {
        world.round.physics.remove(roller_id(seat));
        world.round.rollers[seat].standing = Standing::Wet { since: 0, place: 8 };
    }
    for seat in 0..2 {
        let x = seat as f32 * 40.0;
        world.round.physics.place(
            roller_id(seat),
            vec3(x, LOG_RADIUS + 20.0, 4.0),
            Turn3::NONE,
        );
    }
    let mut won = Vec::new();
    for _ in 0..HZ * 2 {
        let mut events = Vec::new();
        world.step(&Input::default(), &mut events);
        won.extend(
            events
                .into_iter()
                .filter(|event| matches!(event, Event::Won { .. })),
        );
        if !won.is_empty() {
            break;
        }
    }
    assert_eq!(won, [Event::Won { seats: vec![0, 1] }]);
    assert_eq!(world.round.rollers[0].place(), Some(1));
}
