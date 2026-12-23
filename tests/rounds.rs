//! What holds in every round that shares `party`: bots play goes of it that
//! end, are not decided at once, go to the better players more often than not,
//! and never to someone who holds nothing. Each is one test a round, so they
//! run side by side.

use engine::prelude::*;
use traditions::party::{Event, Phase, Play, next_go, step, team};
use traditions::rounds::{CARDS, Round};
use traditions::{SEATS, Tuning};

fn round(id: &str, seed: u64) -> Round {
    let card = CARDS.iter().position(|card| card.id == id);
    Round::new(card.expect("a round's id"), seed, &Tuning::default())
}

fn of(round: &mut Round) -> &mut dyn Play {
    round.play_mut().expect("a round that shares `party`")
}

/// What one go came to, in seconds after the drum.
struct Go {
    first: f32,
    over: f32,
    winners: Vec<usize>,
}

/// Plays one go, with `inputs` for the people in it, and checks every step.
fn play(round: &mut dyn Play, inputs: &[Input], most: u32) -> Go {
    let tuning = Tuning::default();
    let go = round.party().go;
    let mut first = None;
    for tick in 0..HZ * most {
        let mut events = Vec::new();
        step(round, &tuning, inputs, &mut events);
        traditions::party::check(round).unwrap_or_else(|why| panic!("tick {tick}: {why}"));
        let party = round.party();
        assert_eq!(party.go, go, "a new go began by itself");
        let now = tick.saturating_sub(traditions::steps(1.5)) as f32 * DT;
        let mark = |event: &Event| matches!(event, Event::Out { .. } | Event::Finished { .. });
        if first.is_none() && (events.iter().any(mark) || party.phase == Phase::Over) {
            first = Some(now);
        }
        if let Some(Event::Won { seats }) = events
            .iter()
            .find(|event| matches!(event, Event::Won { .. }))
        {
            let over = now;
            return Go {
                first: first.unwrap_or(over).min(over),
                over,
                winners: seats.clone(),
            };
        }
    }
    panic!("nobody had won after {most} seconds");
}

fn middle(of: &mut [f32]) -> f32 {
    of.sort_by(f32::total_cmp);
    of[of.len() / 2]
}

/// How a round's goes among bots are to come out.
struct Bounds {
    /// The seconds within which every go is over.
    most: u32,
    /// Between which the middle one is over.
    over: std::ops::Range<f32>,
    /// Nobody is out, or home, before this.
    first: f32,
    /// Whether it is two teams of four.
    teams: bool,
}

fn goes_well(id: &str, bounds: &Bounds) {
    let (mut over, mut first) = (Vec::new(), Vec::new());
    let (mut better, mut won) = (0, 0);
    let goes = 40;
    for seed in 0..goes {
        let mut round = round(id, seed);
        let round = of(&mut round);
        // Half of them are good at it: a team, or every other pair of seats.
        let good = |seat: usize| match bounds.teams {
            true => team(seat) == (seed % 2) as usize,
            false => (seat / 2 + seed as usize).is_multiple_of(2),
        };
        for seat in 0..SEATS {
            round.party_mut().minds[seat].skill = if good(seat) { 0.9 } else { 0.1 };
        }
        // Set up again, for a round that has the skill in it from the start.
        next_go(round, &Tuning::default());
        let go = play(round, &[], bounds.most);
        assert!(
            go.first > bounds.first,
            "{id}, seed {seed}: the first was out or home after {} s",
            go.first
        );
        won += go.winners.len();
        better += go.winners.iter().filter(|&&seat| good(seat)).count();
        first.push(go.first);
        over.push(go.over);
    }
    let (first, half) = (middle(&mut first), middle(&mut over));
    println!(
        "{id}: over after {:.0} to {:.0} s, {half:.0} in the middle; first after {first:.0}; \
         {better} of {won} wins to the better half",
        over[0],
        over[over.len() - 1],
    );
    assert!(bounds.over.contains(&half), "{id}: over after {half} s");
    assert!(
        better * 100 >= won * 58,
        "{id}: the better half has {better} of {won} wins"
    );
}

/// Someone who holds nothing does not win. In a round of teams the other three
/// may still do it without them, but not often.
fn nothing_wins_nothing(id: &str, most: u32, allowed: usize) {
    let goes = 60;
    let mut won = 0;
    for seed in 100..100 + goes {
        let mut round = round(id, seed);
        let go = play(of(&mut round), &[Input::NONE], most);
        won += usize::from(go.winners.contains(&0));
    }
    println!("{id}: holding nothing won {won} of {goes}");
    assert!(won <= allowed, "{id}: holding nothing won {won} of {goes}");
}

fn plays_the_same_twice(id: &str) {
    let play_it = || {
        let mut round = round(id, 7);
        play(of(&mut round), &[], 200);
        round
    };
    assert_eq!(play_it(), play_it(), "{id}");
}

/// Whatever a person presses, what must hold in a round holds.
fn takes_any_buttons(id: &str) {
    for seed in 0..12 {
        let mut round = round(id, seed);
        let round = of(&mut round);
        let mut rng = Rng::new(seed + 900);
        let mut input = Input::NONE;
        for tick in 0..HZ * 45 {
            if tick % 12 == 0 {
                input = Input {
                    left: rng.chance(0.3),
                    right: rng.chance(0.3),
                    up: rng.chance(0.3),
                    down: rng.chance(0.3),
                    a: rng.chance(0.3),
                    b: rng.chance(0.3),
                    ..Input::NONE
                };
            }
            step(round, &Tuning::default(), &[input], &mut Vec::new());
            traditions::party::check(round)
                .unwrap_or_else(|why| panic!("{id}, seed {seed}, tick {tick}: {why}"));
        }
    }
}

/// A go follows a go, by itself, with the wins kept and everyone back in.
fn goes_on(id: &str) {
    let mut round = round(id, 11);
    let round = of(&mut round);
    for go in 1..=3 {
        assert_eq!(round.party().go, go);
        play(round, &[], 200);
        while round.party().phase == Phase::Over {
            step(round, &Tuning::default(), &[], &mut Vec::new());
        }
        assert!(round.party().wins.iter().sum::<u32>() >= go);
        assert!((0..SEATS).all(|seat| round.is_in(seat)), "{id}: go {go}");
    }
}

macro_rules! rounds {
    ($($id:ident: $bounds:expr, idle wins at most $allowed:expr;)*) => {$(
        mod $id {
            use super::*;

            #[test]
            fn bots_play_it_well() {
                goes_well(stringify!($id), &$bounds);
            }

            #[test]
            fn holding_nothing_is_no_way_to_win() {
                nothing_wins_nothing(stringify!($id), $bounds.most, $allowed);
            }

            #[test]
            fn the_same_seed_plays_the_same_go() {
                plays_the_same_twice(stringify!($id));
            }

            #[test]
            fn any_buttons_will_do() {
                takes_any_buttons(stringify!($id));
            }

            #[test]
            fn a_go_follows_a_go() {
                goes_on(stringify!($id));
            }
        }
    )*};
}

rounds! {
    haka_pei: Bounds { most: 60, over: 15.0..40.0, first: 3.0, teams: false }, idle wins at most 2;
    canal_poles: Bounds { most: 120, over: 20.0..60.0, first: 12.0, teams: false }, idle wins at most 0;
    mamba: Bounds { most: 90, over: 20.0..76.0, first: 1.0, teams: false }, idle wins at most 0;
    clog_race: Bounds { most: 150, over: 20.0..60.0, first: 15.0, teams: true }, idle wins at most 0;
    bo_taoshi: Bounds { most: 100, over: 15.0..80.0, first: 4.0, teams: true }, idle wins at most 12;
    burning_ball: Bounds { most: 90, over: 12.0..70.0, first: 9.0, teams: true }, idle wins at most 25;
    barrel: Bounds { most: 90, over: 15.0..60.0, first: 1.5, teams: false }, idle wins at most 2;
}
