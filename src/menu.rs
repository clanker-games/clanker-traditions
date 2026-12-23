//! The pick screen: the rounds in a list, and a card for the one chosen, with
//! the game it comes from.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Figure};
use crate::hud::{centered, written};
use crate::look::{INK, PANEL};
use crate::party::Keys;
use crate::rounds::CARDS;
use crate::{CANVAS_SIZE, SEATS};

const GOLD: Color = Color::hex(0xf2c230);
const QUIET: Color = Color::hex(0xb9c4dc);
const CARD: Color = Color::rgba(24, 34, 56, 215);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Menu {
    pub chosen: usize,
    pub tick: u32,
    /// The arrows held, and for how long, so that a held one goes on.
    pub held: u32,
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

        centered(d, 14.0, "CLANKER TRADITIONS", 3, INK, ("title", 0));
        let row = 22.0;
        d.rect(
            Rect::new(20.0, 50.0, 196.0, row * CARDS.len() as f32 + 12.0),
            CARD,
        )
        .tag("list", 0);
        for (at, card) in CARDS.iter().enumerate() {
            let y = 56.0 + at as f32 * row;
            let color = if at == self.chosen {
                d.rect(Rect::new(24.0, y, 188.0, row - 2.0), GOLD.with_alpha(50))
                    .tag("chosen", 0);
                d.rect(Rect::new(24.0, y, 4.0, row - 2.0), GOLD)
                    .tag("chosen", 0);
                INK
            } else {
                QUIET
            };
            d.text(vec2(38.0, y + 6.0), card.title, color)
                .tag("round", at as u32);
        }
        let card = &CARDS[self.chosen];
        d.rect(Rect::new(228.0, 50.0, 392.0, 188.0), CARD)
            .tag("card", 0);
        written(d, vec2(240.0, 60.0), card.title, 2, GOLD, ("card", 1));
        let mut y = 84.0;
        for (text, color) in [
            (card.from, QUIET),
            (card.how, INK),
            (card.truth, QUIET),
            (card.buttons, GOLD),
        ] {
            for line in wrapped(text, 46) {
                d.text(vec2(240.0, y), line, color).tag("card", 2);
                y += 11.0;
            }
            y += 8.0;
        }
        let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
        d.rect(Rect::new(0.0, high - 20.0, wide, 20.0), PANEL)
            .tag("hud", 1);
        let hint = "UP AND DOWN CHOOSE   {a} PLAYS";
        centered(d, high - 14.0, hint, 1, INK, ("hint", 0));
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
