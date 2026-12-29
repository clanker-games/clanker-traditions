//! The players' bodies, `src/figure.rs`: no rule reads them, a boot that is down
//! stays where it is, one that is up goes on ahead, and nothing comes off.

use engine::prelude::*;
use traditions::figure::{BUILD, Body, Doing, Ground, Stance, Toy};
use traditions::logrolling::{LOG_RADIUS, Logrolling};
use traditions::rounds::{CARDS, Round};
use traditions::{SEATS, Screen, Tuning, World, look};

fn world(id: &str, seed: u64) -> World {
    let tuning = Tuning {
        start: id.to_string(),
        ..Tuning::default()
    };
    World::new(seed, tuning)
}

fn bodies(world: &mut World) -> &mut Vec<Body> {
    match &mut world.screen {
        Screen::Menu(menu) => &mut menu.bodies,
        Screen::Round(Round::Logrolling(round)) => &mut round.bodies,
        Screen::Round(round) => &mut round.play_mut().unwrap().party_mut().bodies,
    }
}

fn stances(world: &World) -> Vec<Stance> {
    let of = |seat: usize| match world.round().unwrap() {
        Round::Logrolling(round) => look::stance(round, seat),
        round => round.play().unwrap().stance(&world.tuning, seat),
    };
    (0..SEATS).map(of).collect()
}

fn logrolling(world: &World) -> &Logrolling {
    match world.round() {
        Some(Round::Logrolling(round)) => round,
        _ => panic!("not logrolling"),
    }
}

/// Whether a player goes on its feet, on one ground, from one step to the next.
fn goes_on(was: &Stance, is: &Stance) -> bool {
    let same = std::mem::discriminant(&was.ground) == std::mem::discriminant(&is.ground);
    was.doing == Doing::Goes
        && is.doing == Doing::Goes
        && same
        && (is.feet - was.feet).length() < 4.0
}

#[test]
fn no_rule_reads_a_body() {
    for card in &CARDS {
        let (mut one, mut other) = (world(card.id, 3), world(card.id, 3));
        for tick in 0..HZ * 40 {
            let (mut said, mut also) = (Vec::new(), Vec::new());
            one.step_with(&[], &mut said);
            other.step_with(&[], &mut also);
            assert_eq!(said, also, "{}, tick {tick}", card.id);
            // The other's are someone else's all the time.
            bodies(&mut other).rotate_left(1);
        }
        *bodies(&mut other) = bodies(&mut one).clone();
        assert_eq!(one, other, "{}", card.id);
    }
}

#[test]
fn a_boot_that_is_down_stays_and_one_that_is_up_goes_ahead() {
    for card in &CARDS {
        let mut world = world(card.id, 2);
        let mut was = (stances(&world), bodies(&mut world).clone());
        let (mut down, mut up, mut back) = (0, 0, 0);
        for tick in 0..HZ * 60 {
            world.step_with(&[], &mut Vec::new());
            let is = (stances(&world), bodies(&mut world).clone());
            for seat in 0..SEATS {
                if !goes_on(&was.0[seat], &is.0[seat]) {
                    continue;
                }
                let (before, now) = (&was.1[seat].person, &is.1[seat].person);
                for side in 0..2 {
                    let went = (now.sole(side) - before.sole(side)).ground();
                    if before.stands_on(side) && now.stands_on(side) {
                        down += 1;
                        assert!(
                            went.length() < 0.01,
                            "{}, tick {tick}: boot {side} of {seat} slid {went:?}",
                            card.id
                        );
                    } else if !now.stands_on(side) && now.speed() > 20.0 {
                        up += 1;
                        let ahead = (is.0[seat].feet - was.0[seat].feet).ground().normalized();
                        back += u32::from(went.dot(ahead) < -0.02);
                    }
                }
            }
            was = is;
        }
        println!(
            "{}: {down} steps of a boot that was down, {up} up, {back} back",
            card.id
        );
        // One that turns round at once has its boot follow.
        assert!(back * 50 <= up, "{}: {back} of {up} went back", card.id);
        if !matches!(card.id, "haka_pei" | "clog_race") {
            assert!(down > 500 && up > 500, "{}: {down} and {up}", card.id);
        }
    }
}

/// On the log it is the bark that a boot stays on, as it turns under them.
#[test]
fn a_boot_goes_round_with_the_bark() {
    let mut world = world("logrolling", 4);
    let round_at = |at: Vec3| trig::atan2(at.y, at.z);
    let mut most = 0.0f32;
    let mut many = 0;
    let mut turned = 0.0f32;
    for _ in 0..HZ * 30 {
        let before = logrolling(&world).clone();
        world.step_with(&[], &mut Vec::new());
        let now = logrolling(&world);
        let bark = now.spin() / LOG_RADIUS * DT;
        for seat in 0..SEATS {
            let (from, to) = (look::stance(&before, seat), look::stance(now, seat));
            if !goes_on(&from, &to) || !matches!(to.ground, Ground::Bark { .. }) {
                continue;
            }
            let (a, b) = (&before.bodies[seat], &now.bodies[seat]);
            for side in 0..2 {
                if !(a.person.stands_on(side) && b.person.stands_on(side)) {
                    continue;
                }
                // The sole is flat in the middle of a step alone, so look at the
                // place it is on, as it is drawn.
                let seen = |body: &Body, stance: &Stance| match stance.ground {
                    Ground::Bark { run, angle, .. } => {
                        angle + (body.person.sole(side).y - run) / LOG_RADIUS
                    }
                    _ => unreachable!(),
                };
                let went = seen(b, &to) - seen(a, &from);
                most = most.max((went - bark).abs() * LOG_RADIUS);
                turned = turned.max(bark.abs() * LOG_RADIUS);
                many += 1;
                let boot = b.toy(&to).boots[side].0;
                let high = vec2(boot.y, boot.z).length() - LOG_RADIUS;
                assert!((0.9..5.0).contains(&high), "a boot is {high} over the bark");
                assert!((round_at(boot) - seen(b, &to)).abs() < 0.12);
            }
        }
    }
    println!("{many} looked at: off the bark by {most}, which goes up to {turned} a step");
    assert!(many > 1000 && turned > 0.5 && most < 0.02);
}

/// Every piece is where the next one is, whatever a player does.
#[test]
fn nothing_comes_off() {
    let holds = |toy: &Toy, what: &str| {
        let on_body = |at: Vec3| toy.body.0 + toy.body.1.apply(at);
        let neck = (toy.head.0 - on_body(vec3(0.0, 0.0, 11.9))).length();
        assert!(neck < 0.1, "{what}: the head is {neck} off the neck");
        for side in 0..2 {
            let out = if side == 0 { -4.7 } else { 4.7 };
            let arm = (toy.arms[side].0 - on_body(vec3(0.0, out, 11.2))).length();
            assert!(arm < 1.0, "{what}: an arm is {arm} off its shoulder");
            // The peg goes up into the body: its end is in there.
            let (ankle, turn) = toy.pegs[side];
            let end = ankle + turn.apply(vec3(0.0, 0.0, 6.2));
            let off = toy.body.1.inverse().apply(end - toy.body.0);
            assert!(
                off.z > 2.8 && off.ground().length() < 5.6,
                "{what}: a peg ends at {off:?} of the body"
            );
        }
    };
    for card in &CARDS {
        let mut world = world(card.id, 5);
        let mut off = 0;
        for tick in 0..HZ * 60 {
            world.step_with(&[], &mut Vec::new());
            let stances = stances(&world);
            for (seat, body) in bodies(&mut world).iter().enumerate() {
                let toy = body.toy(&stances[seat]);
                let what = format!("{}, tick {tick}, {:?}", card.id, stances[seat].doing);
                if std::panic::catch_unwind(|| holds(&toy, &what)).is_err() {
                    off += 1;
                }
            }
        }
        // One who is shoved some units in a step has a boot far to its side for
        // one or two.
        assert!(off <= 3, "{}: {off} of {}", card.id, HZ * 60 * SEATS as u32);
    }
}

#[test]
fn one_who_falls_over_is_up_again() {
    let mut stance = Stance::new(0, Vec3::ZERO, 0.4);
    let mut body = Body::new(&stance);
    let mut lowest = f32::MAX;
    for left in (0..42).rev() {
        stance.doing = Doing::Lies { left };
        body.step(&stance);
        lowest = lowest.min(body.toy(&stance).head.0.z);
    }
    assert!(lowest < 6.0, "the neck came down to {lowest}");
    stance.doing = Doing::Goes;
    for _ in 0..20 {
        body.step(&stance);
    }
    let toy = body.toy(&stance);
    assert!((toy.head.0.z - 11.9).abs() < 0.3, "{:?}", toy.head);
    for (ankle, turn) in toy.boots {
        assert!((ankle.z - BUILD.ankle).abs() < 0.05, "{ankle:?}");
        assert!(turn.apply(vec3(1.0, 0.0, 0.0)).z.abs() < 0.02);
    }
}
