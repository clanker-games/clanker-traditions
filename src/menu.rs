//! The pick screen: the rounds in a list, and a card for the one chosen, with
//! the game it comes from. Up and down choose and `a` plays, or a finger or the
//! mouse does both.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::SEATS;
use crate::figure::{Arms, Figure};
use crate::hud::{button, centered, written};
use crate::look::{CARD, GOLD, INK};
use crate::party::Keys;
use crate::rounds::CARDS;

const QUIET: Color = Color::hex(0xb9c4dc);

/// The list, with a row a thumb finds for each round, and the card beside it.
const LIST: Rect = Rect::new(12.0, 40.0, 220.0, 304.0);
const PAPER: Rect = Rect::new(240.0, 40.0, 388.0, 304.0);
pub const PLAY: Rect = Rect::new(252.0, 292.0, 364.0, 44.0);
/// How many letters fit a line of the card: of twice the font's size, and of
/// the font's own.
pub const LARGE: usize = 22;
pub const SMALL: usize = 45;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Menu {
    pub chosen: usize,
    pub tick: u32,
    /// The arrows held, and for how long, so that a held one goes on.
    pub held: u32,
}

/// What a finger or the mouse is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    Row(usize),
    Play,
}

/// The row of the card `at` in the list.
pub fn row(at: usize) -> Rect {
    let high = LIST.h / CARDS.len() as f32;
    Rect::new(LIST.x, LIST.y + at as f32 * high, LIST.w, high)
}

pub fn tapped(at: Vec2) -> Option<Tap> {
    if PLAY.contains(at) {
        return Some(Tap::Play);
    }
    (0..CARDS.len())
        .find(|&card| row(card).contains(at))
        .map(Tap::Row)
}

impl Menu {
    pub fn new(chosen: usize) -> Menu {
        Menu {
            chosen,
            tick: 0,
            held: 0,
        }
    }

    /// Whether the choice moved.
    pub fn step(&mut self, keys: Keys) -> bool {
        self.tick += 1;
        let way = keys.y() as i32;
        self.held = if way == 0 { 0 } else { self.held + 1 };
        let moves = self.held == 1 || self.held > 24 && self.held.is_multiple_of(8);
        if moves {
            let last = CARDS.len() as i32;
            self.chosen = (self.chosen as i32 + way).rem_euclid(last) as usize;
        }
        moves
    }

    pub fn draw(&self, d: &mut DrawList) {
        let horizon = Color::hex(0xf4dfc0);
        d.clear(horizon);
        d.scene(Camera3::look(vec3(0.0, 150.0, 64.0), vec3(0.0, 0.0, 44.0)))
            .light(vec3(-0.45, 0.6, 1.1))
            .shadows(260.0)
            .soft()
            .tint(Color::rgba(255, 214, 150, 44), Color::rgba(56, 84, 170, 40))
            .sky(Color::hex(0x6d9fdc), horizon);
        d.block(
            vec3(0.0, -200.0, -10.0),
            vec3(1600.0, 800.0, 20.0),
            Color::hex(0x74a850),
        )
        .tag("ground", 0);
        for seat in 0..SEATS {
            let beat = self.tick as f32 * 0.09 + seat as f32 * 1.7;
            let up = trig::sin(beat).max(0.0) * 3.5;
            let at = vec3((seat as f32 - 3.5) * 27.0 + 6.0, 34.0, up);
            let mut figure = Figure::new(seat, at, std::f32::consts::FRAC_PI_2);
            figure.arms = if up > 2.2 { Arms::Up } else { Arms::Swing };
            figure.draw(d);
        }
        d.end_scene();

        centered(d, 9.0, "CLANKER TRADITIONS", 3, INK, ("title", 0));
        d.rect(LIST, CARD).tag("list", 0);
        for (at, card) in CARDS.iter().enumerate() {
            let row = row(at);
            let color = if at == self.chosen {
                d.rect(row, GOLD.with_alpha(60)).tag("chosen", 0);
                d.rect(Rect::new(row.x, row.y, 5.0, row.h), GOLD)
                    .tag("chosen", 0);
                INK
            } else {
                QUIET
            };
            if at > 0 {
                d.rect(
                    Rect::new(row.x + 8.0, row.y, row.w - 16.0, 1.0),
                    INK.with_alpha(28),
                )
                .tag("list", 1);
            }
            d.text_scaled(vec2(row.x + 14.0, row.y + 12.0), card.title, 2, color)
                .tag("round", at as u32);
        }
        let card = &CARDS[self.chosen];
        d.rect(PAPER, CARD).tag("card", 0);
        let left = PAPER.x + 12.0;
        written(d, vec2(left, 50.0), card.title, 3, GOLD, ("card", 1));
        let mut y = 80.0;
        for (text, scale, color) in [
            (card.from, 1, QUIET),
            (card.how, 2, INK),
            (card.buttons, 2, GOLD),
            (card.truth, 1, QUIET),
        ] {
            let wide = if scale == 1 { SMALL } else { LARGE };
            for line in wrapped(text, wide) {
                d.text_scaled(vec2(left, y), line, scale, color)
                    .tag("card", 2);
                y += if scale == 1 { 11.0 } else { 18.0 };
            }
            y += 6.0;
        }
        button(d, PLAY, "{a} PLAY", true, 2);
    }
}

/// `text` cut between words into lines of at most `wide` letters, as shown.
pub fn wrapped(text: &str, wide: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match lines.last_mut() {
            Some(line) if buttons::shown_len(line) + 1 + buttons::shown_len(word) <= wide => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}
