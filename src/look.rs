//! How logrolling looks: one camera for everyone, in front of the log and
//! above it, with the whole log in view, since where the others stand and
//! which way the log turns are what a player plays by.

use engine::prelude::*;

use crate::logrolling::{
    HEIGHT, LOG, LOG_LENGTH, LOG_RADIUS, Logrolling, Phase, Roller, Standing, WATER, roller_id,
};
use crate::{CANVAS_SIZE, SEATS, Tuning, steps};

/// Each seat's shirt and hat, and its name.
pub const COLORS: [(Color, &str); SEATS] = [
    (Color::hex(0xe2483d), "RED"),
    (Color::hex(0x3f7fe0), "BLUE"),
    (Color::hex(0xf2c230), "YELLOW"),
    (Color::hex(0x8a4fd0), "PURPLE"),
    (Color::hex(0xf28a2e), "ORANGE"),
    (Color::hex(0x35c4b8), "TEAL"),
    (Color::hex(0xf07fb4), "PINK"),
    (Color::hex(0xf4f1e8), "WHITE"),
];
pub const SKIN: Color = Color::hex(0xe8b48c);
pub const TROUSERS: Color = Color::hex(0x35415e);
pub const EYES: Color = Color::hex(0x2a2230);

const LIGHT: Vec3 = vec3(-0.45, 0.6, 1.1);
const WARM: Color = Color::rgba(255, 214, 150, 40);
const COOL: Color = Color::rgba(56, 84, 170, 40);
const SKY_TOP: Color = Color::hex(0x5f9ae0);
const HORIZON: Color = Color::hex(0xdfeaf0);

const RIVER: Color = Color::hex(0x2f7fb0);
const DEEP: Color = Color::hex(0x2b78a8);
const FOAM: Color = Color::hex(0xcfeaf5);
const GRASS: Color = Color::hex(0x74a850);
const SHORE: Color = Color::hex(0xa9aeb9);

pub const INK: Color = Color::hex(0xfff8e8);
pub const INK_DARK: Color = Color::hex(0x1b2438);
pub const PANEL: Color = Color::rgba(24, 34, 56, 170);

/// Where the far bank begins, and how far the river goes to each side.
const BANK_Y: f32 = -250.0;
const REACH: f32 = 700.0;

pub fn camera() -> Camera3 {
    Camera3::look(vec3(0.0, 158.0, 178.0), vec3(0.0, -14.0, 26.0))
}

pub fn draw(round: &Logrolling, tuning: &Tuning, d: &mut DrawList) {
    let camera = camera();
    d.clear(HORIZON);
    d.scene(camera)
        .light(LIGHT)
        .shadows(260.0)
        .soft()
        .tint(WARM, COOL)
        .haze(
            Color::rgba(HORIZON.r, HORIZON.g, HORIZON.b, 150),
            420.0,
            1000.0,
        )
        .sky(SKY_TOP, HORIZON);
    draw_banks(d);
    draw_river(round, tuning, d);
    if let Some(log) = round.physics.body(LOG) {
        d.solid("log", log.pos).orient(log.turn).tag("log", 0);
    }
    for seat in 0..SEATS {
        draw_roller(round, seat, d);
    }
    d.end_scene();
    draw_hud(round, tuning, camera, d);
}

fn draw_banks(d: &mut DrawList) {
    let bank = vec3(REACH * 2.0, 400.0, 30.0);
    d.block(vec3(0.0, BANK_Y - 200.0, WATER - 3.0), bank, GRASS)
        .tag("bank", 0);
    d.block(
        vec3(0.0, BANK_Y + 4.0, WATER - 12.0),
        vec3(REACH * 2.0, 20.0, 30.0),
        SHORE,
    )
    .tag("bank", 1);
    // Trees and rocks stand at places worked out from their number.
    for tree in 0..26u32 {
        let across = (tree as f32 - 12.5) * 44.0 + (tree * 37 % 23) as f32;
        let back = BANK_Y - 24.0 - (tree * 53 % 90) as f32;
        d.solid("pine", vec3(across, back, WATER + 11.0))
            .scale(1.0 + (tree * 29 % 10) as f32 * 0.06)
            .turn(tree as f32)
            .no_shadow()
            .tag("pine", tree);
    }
    for rock in 0..9u32 {
        let across = (rock as f32 - 4.0) * 74.0 + (rock * 41 % 31) as f32;
        d.solid(
            "rock",
            vec3(across, BANK_Y + 20.0 + (rock * 17 % 14) as f32, WATER - 2.0),
        )
        .turn(rock as f32 * 1.7)
        .no_shadow()
        .tag("rock", rock);
    }
}

/// The water, with foam that drifts the way the river runs, white water along
/// the log, and arrows of it at the log's ends before the river changes its
/// mind, since the far side of the log is out of sight.
fn draw_river(round: &Logrolling, tuning: &Tuning, d: &mut DrawList) {
    let middle = vec3(0.0, 0.0, WATER - 10.0);
    d.block(middle, vec3(REACH * 2.0, 520.0, 20.0), RIVER)
        .tag("river", 0);
    let (near, far) = (190.0, BANK_Y + 14.0);
    let span = near - far;
    for streak in 0..54u32 {
        let across = (streak * 97 % 54) as f32 / 54.0 * 760.0 - 380.0 + (streak * 31 % 17) as f32;
        let start = (streak * 61 % 54) as f32 / 54.0 * span;
        let y = far + (start + round.river.run * 1.2).rem_euclid(span);
        // None of it runs through the log.
        if across.abs() < LOG_LENGTH / 2.0 + 12.0 && y.abs() < LOG_RADIUS + 6.0 {
            continue;
        }
        let long = 9.0 + (streak * 13 % 9) as f32;
        let (wide, color) = if streak.is_multiple_of(3) {
            (2.4, FOAM)
        } else {
            (5.0, DEEP)
        };
        d.block(vec3(across, y, WATER + 0.2), vec3(wide, long, 0.6), color)
            .no_shadow()
            .tag("foam", streak);
    }
    // White water where the log meets the river, on the side it runs into.
    let warns = round.warns(tuning);
    let way = if warns {
        round.river.next_way
    } else {
        round.river.way
    };
    if round.river.speed == 0.0 && !warns {
        return;
    }
    for ripple in 0..12u32 {
        let across = (ripple as f32 - 5.5) * LOG_LENGTH / 12.0;
        let beat = trig::sin(round.tick as f32 * 0.5 + ripple as f32 * 1.9);
        let (size, high) = if warns {
            (vec3(13.0, 7.0 + 3.0 * beat, 5.0 + 3.0 * beat), 2.0)
        } else {
            (vec3(9.0, 3.0 + beat, 1.6), 0.4)
        };
        let y = -way * (LOG_RADIUS + 3.0 + beat);
        d.block(vec3(across, y, WATER + high), size, FOAM)
            .no_shadow()
            .tag("ripple", ripple);
    }
    if !warns {
        return;
    }
    let (arm, slant) = (13.0, trig::atan2(8.0 * way, 10.0));
    for arrow in 0..6u32 {
        let end = if arrow < 3 { -1.0 } else { 1.0 };
        let along = ((arrow % 3) as f32 * 26.0 + round.tick as f32 * 1.6).rem_euclid(78.0) - 39.0;
        let tip = vec3(end * (LOG_LENGTH / 2.0 + 24.0), way * along, WATER + 1.5);
        for side in [-1.0f32, 1.0] {
            let at = tip + vec3(side * 4.6, -way * 3.7, 0.0);
            d.block(at, vec3(arm, 4.0, 3.0), FOAM)
                .turn(-side * slant)
                .no_shadow()
                .tag("arrow", arrow);
        }
    }
}

fn draw_roller(round: &Logrolling, seat: usize, d: &mut DrawList) {
    let roller = &round.rollers[seat];
    let id = seat as u32;
    let (shirt, _) = COLORS[seat];
    match roller.standing {
        Standing::Wet { since, .. } => draw_swimmer(
            round,
            roller,
            id,
            round.tick.saturating_sub(since),
            shirt,
            d,
        ),
        Standing::Up | Standing::Slipping => {
            let Some(body) = round.physics.body(roller_id(seat)) else {
                return;
            };
            let up = roller.standing == Standing::Up;
            if seat == 0 && up {
                let feet = body.pos - vec3(0.0, 0.0, HEIGHT / 2.0 - 0.4);
                // It lies on the bark, which slopes across the log.
                let lean = trig::atan2(-body.pos.y, body.pos.z - HEIGHT / 2.0);
                d.solid("ring", feet)
                    .orient(Turn3::about(vec3(1.0, 0.0, 0.0), lean))
                    .no_shadow()
                    .shine(0.8)
                    .tag("ring", 0);
            }
            let facing = if roller.faces_camera { 1.0 } else { -1.0 };
            let part = |d: &mut DrawList, at: Vec3, size: Vec3, color: Color| {
                let at = body.turn.apply(vec3(at.x, at.y * facing, at.z));
                d.block(body.pos + at, size, color)
                    .orient(body.turn)
                    .tag("roller", id);
            };
            // Legs go to and fro by the bark they have covered; arms go out
            // the further from the top they are, and flail on the way down.
            let step = trig::sin(roller.legs * 0.32);
            let sway = if up { (1.0 - roller.level) * 14.0 } else { 6.0 };
            for side in [-1.0f32, 1.0] {
                let swing = step * side;
                part(
                    d,
                    vec3(side * 2.2, swing * 3.0, -7.4 + swing.abs() * 0.6),
                    vec3(3.2, 3.8, 5.2),
                    TROUSERS,
                );
                part(
                    d,
                    vec3(side * 5.6, -swing * 2.0, 0.4 + sway.min(4.5)),
                    vec3(2.4, 2.8, 6.0),
                    shirt,
                );
            }
            part(d, vec3(0.0, 0.0, -0.4), vec3(9.0, 6.4, 9.2), shirt);
            part(d, vec3(0.0, 0.0, 7.2), vec3(7.4, 7.0, 6.2), SKIN);
            part(d, vec3(0.0, 3.6, 7.6), vec3(4.6, 0.6, 1.6), EYES);
            part(d, vec3(0.0, 0.0, 11.2), vec3(8.2, 7.8, 2.4), shirt);
        }
    }
}

/// Someone who fell in: a splash, then a head that bobs up and drifts.
fn draw_swimmer(
    round: &Logrolling,
    roller: &Roller,
    id: u32,
    wet: u32,
    shirt: Color,
    d: &mut DrawList,
) {
    let since = wet as f32 * DT;
    // Thrown clear of the log, on the side they went in.
    let side = if roller.pos.y < 0.0 { -1.0 } else { 1.0 };
    let across = roller.pos.x.clamp(-LOG_LENGTH * 0.62, LOG_LENGTH * 0.62);
    let at = vec3(
        across,
        side * (roller.pos.y.abs().max(LOG_RADIUS + 10.0) + (since * 9.0).min(16.0)),
        WATER,
    );
    if since < 0.7 {
        for drop in 0..9u32 {
            let (away_y, away_x) = trig::sin_cos(drop as f32 * 0.7 + id as f32);
            let speed = 26.0 + (drop * 7 % 5) as f32 * 7.0;
            let rise = (70.0 + (drop * 11 % 7) as f32 * 9.0) * since - 200.0 * since * since;
            if rise > 0.0 {
                let place = at + vec3(away_x * speed * since, away_y * speed * since, rise);
                let size = 4.2 - since * 3.0;
                d.block(place, vec3(size, size, size), FOAM)
                    .no_shadow()
                    .tag("drop", id * 16 + drop);
            }
        }
    }
    if since > 0.35 {
        let bob = trig::sin(round.tick as f32 * 0.06 + id as f32) * 1.2;
        let head = at + vec3(0.0, 0.0, 1.6 + bob);
        d.block(head, vec3(7.4, 7.0, 6.2), SKIN).tag("swimmer", id);
        d.block(head + vec3(0.0, 3.6, 0.4), vec3(4.6, 0.6, 1.6), EYES)
            .tag("swimmer", id);
        d.block(head + vec3(0.0, 0.0, 4.0), vec3(8.2, 7.8, 2.4), shirt)
            .tag("swimmer", id);
        let spread = 0.7 + 0.12 * trig::sin(round.tick as f32 * 0.06 + id as f32 + 1.0);
        d.solid("ring", vec3(at.x, at.y, WATER))
            .scale(spread)
            .no_shadow()
            .tag("swimmer", id);
    }
}

/// The words in the middle of the picture, if there are any.
pub fn banner(round: &Logrolling, tuning: &Tuning) -> Option<String> {
    match round.phase {
        Phase::Ready => {
            let beat = steps(tuning.fall.beat).max(1);
            let left = tuning.fall.beats.saturating_sub(round.phase_tick / beat);
            Some(left.max(1).to_string())
        }
        Phase::Rolling if round.phase_tick < steps(0.7) => Some("ROLL!".to_string()),
        Phase::Rolling | Phase::Closing => None,
        Phase::Over => Some(match round.winners[..] {
            [0] => "YOU STAYED DRY!".to_string(),
            [seat] => format!("{} WINS", COLORS[seat].1),
            _ if round.winners.contains(&0) => "DEAD HEAT, AND YOU'RE IN IT".to_string(),
            _ => "DEAD HEAT".to_string(),
        }),
    }
}

/// The line at the bottom: what the buttons do now.
pub fn hint(round: &Logrolling) -> &'static str {
    match (round.phase, round.rollers[0].is_dry()) {
        (Phase::Over, _) => "{a} NEXT FALL   {start} OTHER ROUNDS",
        (Phase::Rolling, false) => "{a} START AGAIN   {start} OTHER ROUNDS",
        _ => "RUN AGAINST THE ROLL WITH UP AND DOWN, LEFT AND RIGHT WALK ALONG IT",
    }
}

fn centered(
    d: &mut DrawList,
    y: f32,
    text: &str,
    scale: u32,
    color: Color,
    tag: (&'static str, u32),
) {
    let wide = (buttons::shown_len(text) as u32 * 8 * scale) as f32;
    let x = ((CANVAS_SIZE.0 as f32 - wide) / 2.0).round();
    let drop = scale as f32;
    d.text_scaled(vec2(x + drop, y + drop), text, scale, INK_DARK)
        .tag(tag.0, tag.1);
    d.text_scaled(vec2(x, y), text, scale, color)
        .tag(tag.0, tag.1);
}

fn draw_hud(round: &Logrolling, tuning: &Tuning, camera: Camera3, d: &mut DrawList) {
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    // Everyone's color along the top: dimmed once they are in, with a mark for
    // each fall they have won.
    let each = 40.0;
    let left = (wide - each * SEATS as f32) / 2.0;
    d.rect(
        Rect::new(left - 6.0, 6.0, each * SEATS as f32 + 8.0, 24.0),
        PANEL,
    )
    .tag("hud", 0);
    for (seat, roller) in round.rollers.iter().enumerate() {
        let x = left + seat as f32 * each;
        let (color, _) = COLORS[seat];
        let shown = if roller.is_dry() {
            color
        } else {
            Color::rgba(color.r, color.g, color.b, 70)
        };
        d.rect(Rect::new(x, 10.0, 16.0, 16.0), shown)
            .tag("seat", seat as u32);
        if seat == 0 {
            d.rect_outline(Rect::new(x - 2.0, 8.0, 20.0, 20.0), INK)
                .tag("seat", 0);
        }
        d.text(
            vec2(x + 20.0, 14.0),
            round.wins[seat].min(99).to_string(),
            INK,
        )
        .tag("wins", seat as u32);
    }
    if let Some(text) = banner(round, tuning) {
        let scale = if text.len() > 16 { 2 } else { 4 };
        centered(d, 62.0, &text, scale, INK, ("banner", 0));
    }
    // Who you are, until the log is well under way.
    let new_here = round.phase == Phase::Ready
        || round.phase == Phase::Rolling && round.phase_tick < steps(2.0);
    if new_here && let Some(body) = round.physics.body(roller_id(0)) {
        let above = body.pos + vec3(0.0, 0.0, HEIGHT * 0.5 + 12.0);
        if let Some(at) = camera.project(above, CANVAS_SIZE) {
            let at = vec2((at.x - 12.0).round(), (at.y - 8.0).round());
            d.text(at + vec2(1.0, 1.0), "YOU", INK_DARK).tag("you", 0);
            d.text(at, "YOU", INK).tag("you", 0);
        }
    }
    if let Some(place) = round.rollers[0].place()
        && round.phase == Phase::Rolling
    {
        let text = format!("YOU'RE IN, {} OF {SEATS}", ordinal(place));
        centered(d, 62.0, &text, 2, INK, ("place", 0));
    }
    d.rect(Rect::new(0.0, high - 20.0, wide, 20.0), PANEL)
        .tag("hud", 1);
    centered(d, high - 14.0, hint(round), 1, INK, ("hint", 0));
}

fn ordinal(place: u32) -> String {
    let end = match place {
        1 => "ST",
        2 => "ND",
        3 => "RD",
        _ => "TH",
    };
    format!("{place}{end}")
}
