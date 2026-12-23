//! What a round writes over its picture: everyone's color and wins along the
//! top, the count and the winner in the middle, who you are, and what the
//! buttons do along the bottom.

use engine::prelude::*;

use crate::look::{COLORS, INK, INK_DARK, PANEL};
use crate::party::{Phase, Play};
use crate::{CANVAS_SIZE, SEATS, Tuning, steps};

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
    /// What the buttons do.
    pub hint: String,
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
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    let each = 40.0;
    let left = (wide - each * SEATS as f32) / 2.0;
    d.rect(
        Rect::new(left - 6.0, 6.0, each * SEATS as f32 + 8.0, 24.0),
        PANEL,
    )
    .tag("hud", 0);
    for (seat, &(color, _)) in COLORS.iter().enumerate() {
        let x = left + seat as f32 * each;
        let shown = if round.is_in(seat) || party.winners.contains(&seat) {
            color
        } else {
            color.with_alpha(70)
        };
        d.rect(Rect::new(x, 10.0, 16.0, 16.0), shown)
            .tag("seat", seat as u32);
        if seat == 0 {
            d.rect_outline(Rect::new(x - 2.0, 8.0, 20.0, 20.0), INK)
                .tag("seat", 0);
        }
        d.text(
            vec2(x + 20.0, 14.0),
            party.wins[seat].min(99).to_string(),
            INK,
        )
        .tag("wins", seat as u32);
    }
    if let Some(line) = &words.line {
        centered(d, 36.0, line, 1, INK, ("line", 0));
    }
    match party.phase {
        Phase::Ready => {
            let beat = steps(tuning.party.beat).max(1);
            let left = tuning.party.beats.saturating_sub(party.phase_tick / beat);
            centered(d, 62.0, &left.max(1).to_string(), 4, INK, ("banner", 0));
        }
        Phase::Playing if party.phase_tick < steps(0.8) => {
            centered(d, 62.0, words.go, 4, INK, ("banner", 0));
        }
        Phase::Playing => {
            if let Some(out) = words.out.as_ref().filter(|_| !round.is_in(0)) {
                let scale = if out.len() > 38 { 1 } else { 2 };
                centered(d, 62.0, out, scale, INK, ("place", 0));
            }
        }
        Phase::Over => {
            let text = words.won.clone().unwrap_or_else(|| winner(&party.winners));
            let scale = if text.len() > 18 { 2 } else { 4 };
            centered(d, 62.0, &text, scale, INK, ("banner", 0));
        }
    }
    // Who you are, until the go is under way.
    let new_here = party.phase == Phase::Ready || party.playing() && party.phase_tick < steps(2.5);
    if let Some(at) = words
        .you
        .filter(|_| new_here)
        .and_then(|head| camera.project(head, CANVAS_SIZE))
    {
        let at = vec2((at.x - 12.0).round(), (at.y - 12.0).round());
        written(d, at, "YOU", 1, INK, ("you", 0));
    }
    d.rect(Rect::new(0.0, high - 20.0, wide, 20.0), PANEL)
        .tag("hud", 1);
    let again = match party.phase {
        Phase::Over => Some("{a} NEXT GO   {start} OTHER ROUNDS"),
        Phase::Playing if !round.is_in(0) => Some("{a} START AGAIN   {start} OTHER ROUNDS"),
        _ => None,
    };
    centered(
        d,
        high - 14.0,
        again.unwrap_or(&words.hint),
        1,
        INK,
        ("hint", 0),
    );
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
