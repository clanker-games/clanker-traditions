//! The game: its assets folder is its asset list, the log looks as it is, the
//! pick screen starts every round, and every frame can be drawn by the GPU.

use std::path::Path;

use engine::assets::{Assets, check_folder};
use engine::parts::check_gpu;
use engine::prelude::*;
use traditions::logrolling::{LOG_LENGTH, LOG_RADIUS};
use traditions::rounds::{CARDS, Round};
use traditions::{SEATS, Screen, Tuning, World};

fn begun(id: &str, seed: u64) -> World {
    let start = id.to_string();
    World::new(
        seed,
        Tuning {
            start,
            ..Tuning::default()
        },
    )
}

fn tagged(world: &World, kind: &str) -> usize {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.commands()
        .iter()
        .filter(|command| command.tag.is_some_and(|tag| tag.kind == kind))
        .count()
}

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

/// The log is drawn by the numbers the physics turn it by.
#[test]
fn the_log_s_mesh_is_its_body() {
    let assets = Assets::load(World::ASSETS).expect("the assets load");
    let log = assets.mesh("log").expect("a mesh named log");
    let (mut wide, mut long) = (0.0f32, 0.0f32);
    for corner in log.corners() {
        wide = wide.max(vec2(corner.x, corner.y).length());
        long = long.max(corner.height.abs() * 2.0);
    }
    assert!((wide - LOG_RADIUS).abs() < 0.05, "{wide}");
    assert_eq!(long, LOG_LENGTH);
}

/// Every player on the log is drawn, and the person's own has the ring.
#[test]
fn everyone_is_in_view_when_a_fall_begins() {
    let world = begun("logrolling", 1);
    let Some(Round::Logrolling(round)) = world.round() else {
        panic!("not logrolling");
    };
    for roller in &round.rollers {
        let at = traditions::look::camera()
            .project(roller.pos, World::CANVAS_SIZE)
            .expect("in front of the camera");
        assert!(
            (40.0..600.0).contains(&at.x) && (60.0..300.0).contains(&at.y),
            "{at:?}"
        );
    }
    assert_eq!(tagged(&world, "ring"), 1);
    assert!(tagged(&world, "roller") >= 7 * SEATS);
}

/// The person can see where they are as every other round begins.
#[test]
fn you_are_in_view_when_a_round_begins() {
    for card in &CARDS[1..] {
        let world = begun(card.id, 1);
        let seen = engine::seen(&world);
        let me = seen
            .tag("player", 0)
            .unwrap_or_else(|| panic!("{}: you are not drawn", card.id));
        assert!(me.seen > 40 && me.off < 0.1, "{}: {me:?}", card.id);
        assert!(tagged(&world, "ring") >= 1, "{}: no ring", card.id);
        assert!(tagged(&world, "you") >= 1, "{}: no name", card.id);
    }
}

/// Down the list and back to the top, and `a` plays what is chosen; `start`
/// comes back to it.
#[test]
fn the_pick_screen_starts_every_round() {
    for (at, card) in CARDS.iter().enumerate() {
        let mut world = World::new(3, Tuning::default());
        let press = |input: Input, world: &mut World| {
            world.step(&input, &mut Vec::new());
            world.step(&Input::NONE, &mut Vec::new());
        };
        let (down, a, start) = (
            Input {
                down: true,
                ..Input::NONE
            },
            Input {
                a: true,
                ..Input::NONE
            },
            Input {
                start: true,
                ..Input::NONE
            },
        );
        for _ in 0..at {
            press(down, &mut world);
        }
        press(a, &mut world);
        assert!(world.round().is_some());
        assert_eq!(world.card, at, "{}", card.id);
        press(start, &mut world);
        let Screen::Menu(menu) = &world.screen else {
            panic!("{}: `start` did not leave it", card.id);
        };
        assert_eq!(menu.chosen, at);
    }
}

/// The launcher's time played: a round is, from its drum through a go you are
/// out of to the next one, which begins by itself, and the pick screen is not.
#[test]
fn a_round_is_time_played_and_the_pick_screen_is_not() {
    let (a, start) = (
        Input {
            a: true,
            ..Input::NONE
        },
        Input {
            start: true,
            ..Input::NONE
        },
    );
    for (at, card) in CARDS.iter().enumerate() {
        let mut world = World::new(3, Tuning::default());
        if let Screen::Menu(menu) = &mut world.screen {
            menu.chosen = at;
        }
        world.step(&Input::NONE, &mut Vec::new());
        assert!(!world.in_play(0), "{}: the pick screen", card.id);
        world.step(&a, &mut Vec::new());
        let (mut over, mut next) = (false, false);
        for _ in 0..HZ * 200 {
            assert!(world.in_play(0), "{}", card.id);
            world.step(&Input::NONE, &mut Vec::new());
            let now = world.round().is_some_and(Round::over);
            next = over && !now;
            over = now;
            if next {
                break;
            }
        }
        assert!(next, "{}: no next go by itself", card.id);
        assert!(world.in_play(0), "{}: the next go", card.id);
        world.step(&start, &mut Vec::new());
        assert!(!world.in_play(0), "{}: back on the pick screen", card.id);
    }
}

/// What the pick screen says fits its card, and what a round writes stays on
/// the canvas, through a go of bots and the end of it.
#[test]
fn the_words_fit() {
    for card in &CARDS {
        let lines = |text, wide| traditions::menu::wrapped(text, wide).len();
        let (small, large) = (traditions::menu::SMALL, traditions::menu::LARGE);
        let small = lines(card.from, small) + lines(card.truth, small);
        let large = lines(card.how, large) + lines(card.buttons, large);
        let high = small * 11 + large * 18 + 18;
        assert!(high <= 210, "{}: {high} high", card.id);
        let mut world = begun(card.id, 2);
        for frame in 0..HZ * 100 {
            world.step_with(&[], &mut Vec::new());
            if !frame.is_multiple_of(10) {
                continue;
            }
            let mut list = DrawList::new();
            world.draw(&mut list);
            for command in list.commands() {
                if let Op::Text {
                    text, pos, scale, ..
                } = &command.op
                {
                    let wide = (buttons::shown_len(text) as u32 * 8 * scale) as f32;
                    let on = pos.x >= 0.0 && pos.x + wide <= 640.0;
                    let of_a_place = command
                        .tag
                        .is_some_and(|tag| matches!(tag.kind, "mark" | "you"));
                    assert!(on || of_a_place, "{}: {text:?} at {pos:?}", card.id);
                }
            }
            if world.round().is_some_and(Round::over) {
                break;
            }
        }
    }
}

/// A game in 3D is drawn by the GPU in its window: the pick screen, and every
/// round from its drum through a go.
#[test]
fn every_frame_with_a_scene_is_drawn_on_the_gpu() {
    let mut starts = vec!["menu"];
    starts.extend(CARDS.iter().map(|card| card.id));
    std::thread::scope(|scope| {
        for start in starts {
            scope.spawn(move || {
                let mut world = begun(start, 1);
                let script = Script::parse_inline(
                    "wait:120 right+a:200 up:200 left+a:200 down+b:200 a:5 wait:600",
                )
                .expect("a valid script");
                if start == "menu" {
                    world.step(&Input::NONE, &mut Vec::new());
                }
                let run = Run::<World>::new(1, world.tuning.clone(), script);
                let mut runner = run.runner();
                for frame in (0..=run.end()).step_by(7) {
                    runner.run_to(frame);
                    let mut list = DrawList::new();
                    runner.state().draw(&mut list);
                    if let Err(why) = check_gpu::<World>(&list) {
                        panic!("{start}, frame {frame}: {why}");
                    }
                }
            });
        }
    });
}
