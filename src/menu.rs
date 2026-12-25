//! The pick screen: the rounds in a list, and a card for the one chosen, with
//! the game it comes from. Up and down choose and `a` plays, or a finger or the
//! mouse does both.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::SEATS;
use crate::figure::{Arms, Body, Doing, Stance};
use crate::hud::{button, centered, written};
use crate::look::{CARD, COOL, CORNERS, GOLD, INK, LIGHT, WARM};
use crate::party::Keys;
use crate::rounds::CARDS;
use crate::scenery::{HILL, STAGE};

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
    /// The toys on the stage.
    pub bodies: Vec<Body>,
}

/// One of the toys on the stage: they stand about, and now and then one jumps.
fn stance(tick: u32, seat: usize) -> Stance {
    let beat = tick as f32 * 0.09 + seat as f32 * 1.7;
    let up = trig::sin(beat).max(0.0) * 3.5;
    let at = vec3((seat as f32 - 3.5) * 27.0 + 6.0, 34.0, up);
    let mut stance = Stance::new(seat, at, std::f32::consts::FRAC_PI_2);
    stance.beat = tick;
    if up > 0.0 {
        stance.doing = Doing::Hops { up: up * 1.4 };
        stance.arms = if up > 2.2 { Arms::Up } else { Arms::Out };
    }
    stance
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
            bodies: (0..SEATS).map(|seat| Body::new(&stance(0, seat))).collect(),
        }
    }

    /// Whether the choice moved.
    pub fn step(&mut self, keys: Keys) -> bool {
        self.tick += 1;
        for (seat, body) in self.bodies.iter_mut().enumerate() {
            body.step(&stance(self.tick, seat));
        }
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
        let horizon = Color::hex(0xf6e3c2);
        d.clear(horizon);
        d.scene(Camera3::look(vec3(0.0, 150.0, 64.0), vec3(0.0, 0.0, 44.0)))
            .light(LIGHT)
            .shadows(260.0)
            .soft()
            .baked(CORNERS)
            .tint(WARM, COOL)
            .haze(horizon.with_alpha(120), 260.0, 900.0)
            .sky(Color::hex(0x4f9be8), horizon);
        draw_stage(self.tick, d);
        for seat in 0..SEATS {
            self.bodies[seat].draw(d, &stance(self.tick, seat));
        }
        d.end_scene();

        centered(d, 9.0, "TRADITIONS", 3, INK, ("title", 0));
        d.rect(LIST, CARD.with_alpha(208)).tag("list", 0);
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
        d.rect(PAPER, CARD.with_alpha(186)).tag("card", 0);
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
        button(d, PLAY, "PLAY ({a})", true, 2);
    }
}

/// The hill and the stage, with a prop from most of the rounds.
fn draw_stage(tick: u32, d: &mut DrawList) {
    for (id, name) in HILL.into_iter().enumerate() {
        d.solid(name, Vec3::ZERO)
            .no_shadow()
            .tag("ground", id as u32);
    }
    for (id, name) in STAGE.into_iter().enumerate() {
        d.solid(name, Vec3::ZERO)
            .no_shadow()
            .tag("stage", id as u32);
    }
    let stands: [(&'static str, f32, f32, f32, f32); 14] = [
        ("pine_a", -150.0, -60.0, 0.0, 1.0),
        ("pine_b", -210.0, -110.0, 1.0, 1.1),
        ("pine_c", -118.0, -120.0, 2.0, 1.0),
        ("palm", 158.0, -50.0, 0.4, 1.1),
        ("palm", 214.0, -110.0, 2.0, 1.2),
        ("banana", 128.0, -100.0, 0.0, 1.4),
        ("cherry_a", 60.0, -170.0, 0.0, 1.1),
        ("jacaranda", -40.0, -190.0, 0.0, 1.0),
        ("goal_pole_0", -136.0, 4.0, 0.0, 0.9),
        ("goal_pole_1", 140.0, 4.0, 0.0, 0.9),
        ("taiko", -158.0, 22.0, 0.5, 0.8),
        ("twigs", 146.0, 40.0, 0.0, 0.7),
        ("tuft_a", -128.0, 74.0, 0.0, 1.0),
        ("flower_a", 122.0, 76.0, 0.0, 1.0),
    ];
    for (id, (name, x, y, turn, scale)) in stands.into_iter().enumerate() {
        d.solid(name, vec3(x, y, -3.0))
            .turn(turn)
            .scale(scale)
            .tag("behind", id as u32);
    }
    for (id, x) in [-136.0, 2.0].into_iter().enumerate() {
        let sway = trig::sin(tick as f32 * 0.03 + x) * 0.05;
        d.solid("garland", vec3(x, 4.0, 76.0))
            .orient(Turn3::about(vec3(1.0, 0.0, 0.0), sway))
            .no_shadow()
            .tag("flags", id as u32);
    }
    for (id, (x, z, name)) in [
        (-190.0, 175.0, "cloud_b"),
        (60.0, 215.0, "cloud_a"),
        (330.0, 160.0, "cloud_b"),
    ]
    .into_iter()
    .enumerate()
    {
        let drift = (tick as f32 * 0.05 + x + 500.0).rem_euclid(1000.0) - 500.0;
        d.solid(name, vec3(drift, -520.0, z))
            .scale(0.6)
            .no_shadow()
            .shine(0.5)
            .tag("cloud", id as u32);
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
