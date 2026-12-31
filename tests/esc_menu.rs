//! The menu Esc opens, a rolling log (the engine's A201).

use engine::prelude::*;
use traditions::rounds::{CARDS, Round};
use traditions::{SEATS, Screen, Tuning, World, esc_menu};

fn world(start: &str) -> World {
    let tuning = Tuning { start: start.to_string(), ..Tuning::default() };
    let mut world = World::new(1, tuning);
    for _ in 0..5 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    world
}

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d.check_vectors().unwrap();
    d
}

fn bounds(points: &[Vec2]) -> Rect {
    let (mut low, mut high) = (points[0], points[0]);
    for point in points {
        low = vec2(low.x.min(point.x), low.y.min(point.y));
        high = vec2(high.x.max(point.x), high.y.max(point.y));
    }
    Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
}

/// Whether `words` are drawn inside `place`, by the boxes of their letters.
fn has_words(d: &DrawList, words: &str, place: Rect) -> bool {
    // Its letters are a run of polygons, each inside `place`, as many as the
    // words have that are no space, and side by side.
    let count = words.chars().filter(|letter| *letter != ' ').count();
    let boxes: Vec<Option<Rect>> = (d.commands().iter())
        .map(|command| match &command.op {
            Op::Polygon { points, .. } => Some(bounds(points)).filter(|at| place.contains_rect(*at)),
            _ => None,
        })
        .collect();
    boxes.windows(count).any(|run| {
        let letters: Vec<Rect> = run.iter().flatten().copied().collect();
        letters.len() == count && {
            let wide = letters[count - 1].right() - letters[0].x;
            let apart = letters.windows(2).all(|two| two[1].x > two[0].x);
            let size = wide / bold_width(words, 1.0);
            // Large enough to read, and no letter higher than the line is.
            apart && size > 9.0 && letters.iter().all(|at| at.h < size)
        }
    })
}

#[test]
fn every_word_is_on_its_side_of_the_log_with_any_number_of_rows() {
    let world = world("logrolling");
    let rows = World::MENU.rows.unwrap();
    for count in 1..=8 {
        for (title, note) in [
            ("Paused", None),
            ("The match goes on", Some(("Unsaved play is lost".to_string(), true))),
        ] {
            let words = (0..count)
                .map(|row| match row {
                    1 => ("Effects".to_string(), Some("100%".to_string())),
                    _ => ("Quit to title".to_string(), None),
                })
                .collect();
            let view = menu_view(&rows, title, words, count / 2, note.clone());
            let d = drawn(&world, &view);
            for row in &view.rows {
                let [x, y, w, h] = row.at;
                let said = row.value.as_ref().map_or(row.words.clone(), |value| format!("{}   < {value} >", row.words));
                assert!(has_words(&d, &said, Rect::new(x, y, w, h)), "{count} rows: `{said}` is off its row");
            }
            let last = view.rows.last().unwrap().at;
            assert!(last[1] + last[3] <= 285.0, "{count} rows: one is in the foam");
            let over = Rect::new(esc_menu::LOG.x, esc_menu::LOG.y, esc_menu::LOG.w, 41.0);
            assert!(has_words(&d, title, over), "{title}");
            if let Some((note, _)) = note {
                assert!(has_words(&d, &note, esc_menu::BOARD), "{note}");
            }
        }
    }
}

#[test]
fn the_board_has_the_wins_of_every_round_and_the_round_chosen_before_one() {
    for card in &CARDS {
        let mut world = world(card.id);
        assert_eq!(esc_menu::wins(&world), [0; SEATS], "{}", card.id);
        if let Screen::Round(Round::Logrolling(round)) = &mut world.screen {
            round.wins[5] = 3;
        } else if let Screen::Round(round) = &mut world.screen {
            round.play_mut().unwrap().party_mut().wins[5] = 3;
        }
        assert_eq!(esc_menu::wins(&world), [0, 0, 0, 0, 0, 3, 0, 0], "{}", card.id);
        let view = menu_of(&world, 0, false).unwrap();
        assert!(has_words(&drawn(&world, &view), "3", esc_menu::BOARD), "{}", card.id);
    }
    let world = world("menu");
    let view = menu_of(&world, 0, false).unwrap();
    assert!(esc_menu::wins(&world).is_empty());
    assert!(has_words(&drawn(&world, &view), CARDS[0].title, esc_menu::BOARD));
}

#[test]
fn who_has_won_the_most_has_their_arms_up() {
    let up = |wins: &[u32]| (0..SEATS).filter(|&seat| esc_menu::cheers(wins, seat)).collect::<Vec<_>>();
    assert_eq!(up(&[0; SEATS]), [0, 3]);
    assert_eq!(up(&[2, 0, 1, 1, 0, 3, 0, 0]), [5]);
    assert_eq!(up(&[2, 0, 2, 1, 0, 1, 0, 0]), [0, 2]);
}
