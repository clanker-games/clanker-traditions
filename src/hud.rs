//! What a round writes over its picture: everyone's color and wins along the
//! top, the count and the winner in the middle, who you are, and what the
//! buttons do along the bottom.
//!
//! It is read on a phone, where the picture is about as tall as a thumb is
//! long, so whatever is needed to play is in letters of twice the font's size:
//! at most `WIDEST` of them to a line. What can be tapped is at least 36 high.

use engine::prelude::*;

use crate::look::{CARD, COLORS, GOLD, INK, INK_DARK, PANEL};
use crate::party::{Phase, Play};
use crate::{CANVAS_SIZE, SEATS, Tuning, steps};

/// The most letters of twice the size in a line across the picture.
pub const WIDEST: usize = 39;

/// Where the two buttons are once you are out or the go is over: to the pick
/// screen, and to the next go, under the thumb that was on `a`.
pub const ROUNDS: Rect = Rect::new(16.0, 306.0, 296.0, 46.0);
pub const AGAIN: Rect = Rect::new(328.0, 306.0, 296.0, 46.0);

/// A line across the middle of the picture, with a drop of shadow.
pub fn centered(
    d: &mut DrawList,
    y: f32,
    text: &str,
    scale: u32,
    color: Color,
    tag: (&'static str, u32),
) {
    let wide = (buttons::shown_len(text) as u32 * 8 * scale) as f32;
    let x = ((CANVAS_SIZE.0 as f32 - wide) / 2.0).round();
    written(d, vec2(x, y), text, scale, color, tag);
}

pub fn written(
    d: &mut DrawList,
    at: Vec2,
    text: &str,
    scale: u32,
    color: Color,
    tag: (&'static str, u32),
) {
    let drop = scale as f32;
    d.text_scaled(at + vec2(drop, drop), text, scale, INK_DARK)
        .tag(tag.0, tag.1);
    d.text_scaled(at, text, scale, color).tag(tag.0, tag.1);
}

/// What a round adds to the words every round has.
#[derive(Clone, Debug, Default)]
pub struct Words {
    /// Shouted as the drum ends.
    pub go: &'static str,
    /// What to do, said until the go is under way.
    pub how: &'static str,
    /// What the buttons do, said all the while.
    pub keys: &'static str,
    /// Under the row of colors: a clock, a score, a place.
    pub line: Option<String>,
    /// Said once the go is over, in place of who won.
    pub won: Option<String>,
    /// Where your head is.
    pub you: Option<Vec3>,
    /// What you are told once you are out.
    pub out: Option<String>,
}

pub fn draw(round: &dyn Play, tuning: &Tuning, camera: Camera3, words: &Words, d: &mut DrawList) {
    let party = round.party();
    let shown: Vec<bool> = (0..SEATS)
        .map(|seat| round.is_in(seat) || party.winners.contains(&seat))
        .collect();
    colors(&party.wins, &shown, d);
    if let Some(line) = &words.line {
        said(d, 35.0, line, ("line", 0));
    }
    match party.phase {
        Phase::Ready => {
            let beat = steps(tuning.party.beat).max(1);
            let left = tuning.party.beats.saturating_sub(party.phase_tick / beat);
            banner(d, &left.max(1).to_string());
        }
        Phase::Playing if party.phase_tick < steps(0.8) => banner(d, words.go),
        Phase::Playing => {
            if let Some(out) = words.out.as_ref().filter(|_| !round.is_in(0)) {
                said(d, 61.0, out, ("place", 0));
            }
        }
        Phase::Over => banner(
            d,
            &words.won.clone().unwrap_or_else(|| winner(&party.winners)),
        ),
    }
    let new_here = party.phase == Phase::Ready || party.playing() && party.phase_tick < steps(3.0);
    if let Some(head) = words.you.filter(|_| new_here) {
        you(camera, head, d);
    }
    match offer(party.phase == Phase::Over, party.playing(), round.is_in(0)) {
        Some(again) => offers(again, d),
        None => foot(words.how, words.keys, new_here, d),
    }
}

/// What is offered beside the other rounds, in a go that is `over`, or that
/// goes on without you.
pub fn offer(over: bool, playing: bool, is_in: bool) -> Option<&'static str> {
    if over {
        Some("NEXT GO ({a})")
    } else if playing && !is_in {
        Some("START AGAIN ({a})")
    } else {
        None
    }
}

/// Everyone's color along the top, dimmed for who is not `shown`, with the
/// goes each has won.
pub fn colors(wins: &[u32], shown: &[bool], d: &mut DrawList) {
    let each = 40.0;
    let left = (CANVAS_SIZE.0 as f32 - each * SEATS as f32) / 2.0;
    d.rect(
        Rect::new(left - 6.0, 4.0, each * SEATS as f32 + 8.0, 26.0),
        PANEL,
    )
    .tag("hud", 0);
    for (seat, &(color, _)) in COLORS.iter().enumerate() {
        let x = left + seat as f32 * each;
        let color = if shown[seat] {
            color
        } else {
            color.with_alpha(70)
        };
        d.rect(Rect::new(x, 9.0, 16.0, 16.0), color)
            .tag("seat", seat as u32);
        if seat == 0 {
            d.rect_outline(Rect::new(x - 2.0, 7.0, 20.0, 20.0), INK)
                .tag("seat", 0);
        }
        let (scale, y) = if wins[seat] > 9 { (1, 13.0) } else { (2, 9.0) };
        let text = wins[seat].min(99).to_string();
        d.text_scaled(vec2(x + 20.0, y), text, scale, INK)
            .tag("wins", seat as u32);
    }
}

/// The word in the middle: the count, what is shouted, who won.
pub fn banner(d: &mut DrawList, text: &str) {
    let scale = match text.len() {
        0..=19 => 4,
        20..=26 => 3,
        _ => 2,
    };
    centered(d, 62.0, text, scale, INK, ("banner", 0));
}

/// A line of what goes on, on a panel of its own, so that it is read over
/// whatever is behind it.
pub fn said(d: &mut DrawList, y: f32, text: &str, tag: (&'static str, u32)) {
    let wide = (buttons::shown_len(text) * 16) as f32 + 16.0;
    let left = ((CANVAS_SIZE.0 as f32 - wide) / 2.0).round();
    d.rect(Rect::new(left, y - 4.0, wide, 23.0), PANEL)
        .tag("hud", 2);
    centered(d, y, text, 2, INK, tag);
}

/// Who you are, over your `head`.
pub fn you(camera: Camera3, head: Vec3, d: &mut DrawList) {
    if let Some(at) = camera.project(head, CANVAS_SIZE) {
        let at = vec2((at.x - 24.0).round(), (at.y - 20.0).round());
        written(d, at, "YOU", 2, INK, ("you", 0));
    }
}

/// The bar along the bottom: what the buttons do, and over it, until the go is
/// under way, what to do with them.
pub fn foot(how: &str, keys: &str, new_here: bool, d: &mut DrawList) {
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    let tall = if new_here { 48.0 } else { 26.0 };
    d.rect(Rect::new(0.0, high - tall, wide, tall), PANEL)
        .tag("hud", 1);
    if new_here {
        centered(d, high - 42.0, how, 2, INK, ("how", 0));
    }
    centered(d, high - 20.0, keys, 2, GOLD, ("hint", 0));
}

/// The two buttons, for a finger, the mouse, or the keys they name.
pub fn offers(again: &str, d: &mut DrawList) {
    button(d, ROUNDS, "ROUNDS ({start})", false, 0);
    button(d, AGAIN, again, true, 1);
}

/// A button on the picture, `main` for the one most are here to press.
pub fn button(d: &mut DrawList, rect: Rect, text: &str, main: bool, id: u32) {
    let (fill, ink) = if main { (GOLD, INK_DARK) } else { (CARD, INK) };
    d.round_rect(rect, 8.0, fill).tag("button", id);
    let wide = (buttons::shown_len(text) * 16) as f32;
    let at = vec2(
        (rect.x + (rect.w - wide) / 2.0).round(),
        (rect.y + rect.h / 2.0 - 7.0).round(),
    );
    d.text_scaled(at, text, 2, ink).tag("button", id);
}

fn winner(winners: &[usize]) -> String {
    match winners {
        [] => "NOBODY WINS".to_string(),
        [0] => "YOU WIN!".to_string(),
        [seat] => format!("{} WINS", COLORS[*seat].1),
        _ if winners.contains(&0) => format!("YOU WIN, WITH {} MORE", winners.len() - 1),
        _ => format!("{} SHARE THE WIN", winners.len()),
    }
}

pub fn ordinal(place: u32) -> String {
    let end = match place {
        1 => "ST",
        2 => "ND",
        3 => "RD",
        _ => "TH",
    };
    format!("{place}{end}")
}
