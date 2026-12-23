//! A phone: every round and the pick screen by fingers alone, and words large
//! enough to read there. A finger on the engine's d-pad or its buttons is the
//! arrows, `a`, `b` and `start`, and one on the picture is the left mouse
//! button, so a script of those is a phone.

use engine::prelude::*;
use traditions::hud::{AGAIN, ROUNDS};
use traditions::menu::{PLAY, row};
use traditions::party::Phase;
use traditions::rounds::{CARDS, Round};
use traditions::{Screen, Tuning, World, taps};

fn at(point: Vec2) -> Input {
    Input {
        mouse_left: true,
        pointer: Some((point.x as i32, point.y as i32)),
        ..Input::NONE
    }
}

fn middle(rect: Rect) -> Vec2 {
    vec2(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
}

/// The finger lifted: the window leaves the pointer where the tap was.
fn lifted(input: &Input) -> Input {
    Input {
        mouse_left: false,
        ..*input
    }
}

fn tap(world: &mut World, point: Vec2) {
    let down = at(point);
    world.step(&down, &mut Vec::new());
    world.step(&lifted(&down), &mut Vec::new());
}

fn begun(id: &str) -> World {
    let start = id.to_string();
    World::new(
        5,
        Tuning {
            start,
            ..Tuning::default()
        },
    )
}

fn phase(world: &World) -> Phase {
    match world.round().and_then(Round::play) {
        Some(round) => round.party().phase,
        None => panic!("no round that shares `party`"),
    }
}

#[test]
fn a_finger_picks_any_round_and_plays_it() {
    for (card, it) in CARDS.iter().enumerate() {
        let mut world = World::new(3, Tuning::default());
        tap(&mut world, middle(row(card)));
        let Screen::Menu(menu) = &world.screen else {
            panic!("a tap on a row only chooses it");
        };
        assert_eq!(menu.chosen, card);
        tap(&mut world, middle(PLAY));
        assert!(world.round().is_some(), "{}", it.id);
        assert_eq!(world.card, card);
    }
}

/// A finger is some 40 of the picture's pixels wide on a phone held sideways.
#[test]
fn what_is_tapped_is_as_large_as_a_finger() {
    let rows = (0..CARDS.len()).map(row);
    for rect in rows.chain([PLAY, ROUNDS, AGAIN]) {
        assert!(rect.w >= 200.0 && rect.h >= 36.0, "{rect:?}");
        assert!(rect.x >= 0.0 && rect.right() <= 640.0 && rect.bottom() <= 360.0);
    }
}

#[test]
fn the_right_half_is_the_main_move_and_the_left_half_is_none() {
    let (left, right) = (vec2(150.0, 180.0), vec2(480.0, 180.0));
    for card in &CARDS {
        let world = begun(card.id);
        let round = world.round().expect("a round");
        let held = |point| taps::held(&at(point), &Input::NONE, round);
        let (on_left, on_right) = (held(left), held(right));
        match card.id {
            "logrolling" => assert!(!on_left.a && !on_right.a),
            "clog_race" => {
                assert!(on_left.left && !on_left.right && !on_left.a);
                assert!(on_right.right && !on_right.left && !on_right.a);
            }
            _ => assert!(!on_left.a && on_right.a, "{}", card.id),
        }
        // The thumb on the d-pad goes on.
        let both = Input {
            up: true,
            ..at(right)
        };
        assert!(taps::held(&both, &Input::NONE, round).up);
    }
}

/// Two thumbs in turn: the engine lets the button go for a step between them.
#[test]
fn two_thumbs_walk_the_clogs() {
    let mut world = begun("clog_race");
    while phase(&world) == Phase::Ready {
        world.step(&Input::NONE, &mut Vec::new());
    }
    let mut feet = Vec::new();
    for point in [vec2(80.0, 200.0), vec2(560.0, 200.0), vec2(90.0, 210.0)] {
        world.step(&at(point), &mut Vec::new());
        let party = world.round().and_then(Round::play).expect("it").party();
        feet.push((party.pressed[0].left, party.pressed[0].right));
        world.step(&lifted(&at(point)), &mut Vec::new());
    }
    assert_eq!(feet, [(true, false), (false, true), (true, false)]);
}

/// Out, a finger starts again or goes back to the pick screen, and a thumb that
/// was down as it ended does neither.
#[test]
fn the_buttons_after_a_go_take_a_finger() {
    for card in &CARDS {
        let over = || {
            let mut world = begun(card.id);
            let thumb = at(middle(ROUNDS));
            for _ in 0..HZ * 200 {
                if world.round().is_some_and(Round::over) {
                    break;
                }
                // Nothing in most rounds, but it is down as the go ends.
                world.step(&thumb, &mut Vec::new());
            }
            assert!(world.round().is_some_and(Round::over), "{}", card.id);
            for _ in 0..HZ {
                world.step(&thumb, &mut Vec::new());
            }
            assert!(world.round().is_some(), "{}: left by itself", card.id);
            world.step(&lifted(&thumb), &mut Vec::new());
            world
        };
        let mut world = over();
        tap(&mut world, middle(ROUNDS));
        assert!(matches!(world.screen, Screen::Menu(_)), "{}", card.id);
        let mut world = over();
        tap(&mut world, middle(AGAIN));
        let round = world.round().expect("still in the round");
        assert!(!round.over(), "{}: no next go", card.id);
    }
}

/// Whoever mashes the button as they go out sees that they did.
#[test]
fn a_press_meant_for_the_go_does_not_start_the_next() {
    let mut world = begun("barrel");
    let mut out_for = 0;
    for tick in 0..HZ * 100 {
        let input = Input {
            a: tick % 8 < 4,
            right: true,
            ..Input::NONE
        };
        world.step(&input, &mut Vec::new());
        let round = world.round().and_then(Round::play).expect("the barrel");
        if round.party().go > 1 {
            break;
        }
        out_for += u32::from(!round.is_in(0));
    }
    assert!(out_for >= traditions::steps(0.7), "{out_for}");
}

#[test]
fn only_a_mouse_has_a_cursor() {
    let shows = |world: &World, input: &Input| {
        let mut list = DrawList::new();
        world.draw_cursor(0, input.pointer, &mut list);
        !list.commands().is_empty()
    };
    let mut world = World::new(1, Tuning::default());
    tap(&mut world, middle(row(3)));
    let finger = lifted(&at(middle(row(5))));
    tap(&mut world, middle(row(5)));
    assert!(!shows(&world, &finger));
    let mouse = lifted(&at(vec2(300.0, 200.0)));
    world.step(&mouse, &mut Vec::new());
    assert!(shows(&world, &mouse));
    tap(&mut world, middle(row(1)));
    assert!(!shows(&world, &finger), "a finger again");
}

/// In a round every word is of twice the font's size or more: that is some
/// three millimeters on a phone. On the pick screen only what is told of the
/// real game is smaller.
#[test]
fn the_words_can_be_read_on_a_phone() {
    for card in &CARDS {
        let mut world = begun(card.id);
        for frame in 0..HZ * 100 {
            world.step(&Input::NONE, &mut Vec::new());
            if frame % 15 != 0 {
                continue;
            }
            let mut list = DrawList::new();
            world.draw(&mut list);
            for command in list.commands() {
                if let Op::Text { text, scale, .. } = &command.op {
                    assert!(*scale >= 2, "{}: {text:?}", card.id);
                }
            }
            if world.round().is_some_and(Round::over) {
                break;
            }
        }
    }
}
