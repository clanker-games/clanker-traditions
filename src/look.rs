//! How logrolling looks: one camera for everyone, in front of the log and
//! above it, with the whole log in view, since where the others stand and
//! which way the log turns are what a player plays by.

use engine::prelude::*;

use crate::figure::{Arms, Doing, Ground, Stance, tipped};
use crate::logrolling::{
    HEIGHT, LOG, LOG_LENGTH, LOG_RADIUS, Logrolling, Phase, Roller, Standing, WATER, roller_id,
};
use crate::scenery::LOG_BANK;
use crate::{SEATS, Tuning, steps};
use crate::{fx, hud};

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

/// The light of a day, for every round: from the left, in front and above, as
/// long as the step from a color to its lit shade.
pub const LIGHT: Vec3 = vec3(-0.42, 0.5, 0.76);
pub const WARM: Color = Color::rgba(255, 206, 128, 44);
pub const COOL: Color = Color::rgba(52, 60, 160, 52);
/// How far down its ramp what stands in a corner goes: see `examples/bake.rs`.
pub const CORNERS: f32 = 1.5;
const SKY_TOP: Color = Color::hex(0x4a93e6);
const HORIZON: Color = Color::hex(0xd6ecf4);

pub const INK: Color = Color::hex(0xfff8e8);
pub const INK_DARK: Color = Color::hex(0x1b2438);
pub const PANEL: Color = Color::rgba(24, 34, 56, 170);
pub const CARD: Color = Color::rgba(24, 34, 56, 215);
pub const GOLD: Color = Color::hex(0xf2c230);

/// Where the far bank begins.
const BANK_Y: f32 = -250.0;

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
        .baked(CORNERS)
        .tint(WARM, COOL)
        .haze(HORIZON.with_alpha(150), 460.0, 1100.0)
        .sky(SKY_TOP, HORIZON);
    draw_banks(d);
    fx::crowd(d, round.tick, round.phase == Phase::Over, fans());
    draw_river(round, tuning, d);
    if let Some(log) = round.physics.body(LOG) {
        for name in ["log", "log_ends"] {
            d.solid(name, log.pos).orient(log.turn).tag("log", 0);
        }
    }
    for seat in 0..SEATS {
        draw_roller(round, seat, d);
    }
    if round.phase == Phase::Over {
        fx::confetti(d, round.phase_tick, vec3(0.0, 10.0, 40.0), 150.0);
    }
    d.end_scene();
    draw_hud(round, tuning, camera, d);
}

/// Those who watch from the benches on the far bank, and the way they look.
fn fans() -> impl Iterator<Item = (Vec3, f32)> {
    (0..21u32).map(|one| {
        let (row, spot) = (one % 3, one / 3);
        let across = -106.0 + spot as f32 * 28.0 + row as f32 * 9.0;
        let high = WATER + 14.0 + row as f32 * 8.0;
        (vec3(across, BANK_Y - 46.0 - row as f32 * 15.0, high), 1.4)
    })
}

/// What stands still.
pub fn draw_banks(d: &mut DrawList) {
    for (id, name) in LOG_BANK.into_iter().enumerate() {
        d.solid(name, vec3(0.0, BANK_Y, WATER))
            .no_shadow()
            .tag("bank", id as u32);
    }
    // Trees stand at places worked out from their number.
    for tree in 0..34u32 {
        let across = (tree as f32 - 16.5) * 33.0 + (tree * 37 % 23) as f32;
        let back = 96.0 + (tree * 53 % 130) as f32;
        let name = ["pine_a", "pine_b", "pine_c"][tree as usize * 7 % 3];
        d.solid(name, vec3(across, BANK_Y - back, WATER + 6.0 + back * 0.07))
            .scale(0.95 + (tree * 29 % 10) as f32 * 0.05)
            .turn(tree as f32)
            .no_shadow()
            .tag("pine", tree);
    }
    for part in 0..4u32 {
        let at = vec3(-240.0 + part as f32 * 120.0, BANK_Y - 20.0, WATER + 60.0);
        d.solid("flags", at).no_shadow().tag("flags", part);
    }
}

/// The water, that goes by the way the river runs with its foam, white water
/// along the log, and arrows of it at the log's ends before the river changes
/// its mind, since the far side of the log is out of sight.
fn draw_river(round: &Logrolling, tuning: &Tuning, d: &mut DrawList) {
    let bob = |own: f32| trig::sin(round.tick as f32 * 0.045 + own);
    let run = (round.river.run * 1.2).rem_euclid(160.0);
    for strip in 0..4u32 {
        let y = BANK_Y - 130.0 + strip as f32 * 160.0 + run;
        d.solid("river", vec3(0.0, y, WATER - 0.6))
            .tag("river", strip);
    }
    let (near, far) = (190.0, BANK_Y + 14.0);
    let span = near - far;
    for lick in 0..60u32 {
        let across = (lick * 97 % 60) as f32 / 60.0 * 800.0 - 400.0 + (lick * 31 % 17) as f32;
        let start = (lick * 61 % 60) as f32 / 60.0 * span;
        let y = far + (start + round.river.run * 1.2).rem_euclid(span);
        // None of it runs through the log.
        if across.abs() < LOG_LENGTH / 2.0 + 12.0 && y.abs() < LOG_RADIUS + 14.0 {
            continue;
        }
        // It comes and goes at the ends of the way.
        let size = ((y - far).min(near - y) / 30.0).clamp(0.05, 1.0);
        d.solid(FOAM[lick as usize % 3], vec3(across, y, WATER + 0.2))
            .turn(bob(lick as f32) * 0.12)
            .scale(size)
            .no_shadow()
            .tag("foam", lick);
    }
    // Felled timber and buoys, to each side of the ring.
    for one in 0..4u32 {
        let side = if one % 2 == 0 { -1.0 } else { 1.0 };
        let y = [-150.0, -186.0, -60.0, -122.0][one as usize];
        let at = vec3(
            side * (212.0 + (one * 23 % 31) as f32),
            y,
            WATER - 1.0 + bob(one as f32),
        );
        d.solid("timber", at)
            .orient(Turn3::about_z(side * 0.3 + bob(one as f32 * 2.0) * 0.05))
            .tag("timber", one);
        let at = vec3(
            side * 150.0,
            [-112.0, -112.0, 84.0, 84.0][one as usize],
            WATER + 1.0,
        );
        let tip = tipped(vec2(bob(one as f32 * 1.7), bob(one as f32 + 2.0)) * 0.16);
        d.solid("buoy", at + vec3(0.0, 0.0, bob(one as f32 * 3.0)))
            .orient(tip)
            .tag("buoy", one);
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
    for ripple in 0..26u32 {
        let across = (ripple as f32 - 12.5) * LOG_LENGTH / 26.0;
        let beat = trig::sin(round.tick as f32 * 0.5 + ripple as f32 * 1.9);
        let size = if warns {
            6.2 + 2.6 * beat
        } else {
            3.3 + 1.3 * beat
        };
        let y = -way * (LOG_RADIUS + 2.0 + beat);
        d.solid("drop", vec3(across, y, WATER + size * 0.2))
            .scale(size)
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
            d.block(at, vec3(arm, 4.4, 3.0), INK)
                .turn(-side * slant)
                .shine(0.9)
                .no_shadow()
                .tag("arrow", arrow);
        }
    }
}

const FOAM: [&str; 3] = ["foam_0", "foam_1", "foam_2"];

/// How far round from the top of the log the bark under a place is, in radians:
/// more than 0 toward the camera.
pub fn round(y: f32) -> f32 {
    let y = (y / LOG_RADIUS).clamp(-0.85, 0.85);
    trig::atan2(y, (1.0 - y * y).sqrt())
}

/// How a player stands: running on the bark, on the way down, or in the water.
pub fn stance(round: &Logrolling, seat: usize) -> Stance {
    let roller = &round.rollers[seat];
    let facing = if roller.faces_camera { 1.0 } else { -1.0 };
    let heading = facing * std::f32::consts::FRAC_PI_2;
    let won = round.phase == Phase::Over && round.winners.contains(&seat);
    let body = round.physics.body(roller_id(seat));
    let (Some(body), Standing::Up | Standing::Slipping) = (body, roller.standing) else {
        let (at, since) = went_in(round, seat);
        let bob = trig::sin(round.tick as f32 * 0.06 + seat as f32) * 1.2;
        // Under at first, and then up.
        let under = (1.0 - since / 0.5).max(0.0) * 16.0;
        let side = at.y.signum();
        let feet = at + vec3(0.0, 0.0, bob - 11.5 - under);
        let mut stance = Stance::new(seat, feet, side * std::f32::consts::FRAC_PI_2);
        stance.doing = Doing::Swims;
        stance.beat = round.tick;
        stance.tag = "swimmer";
        return stance;
    };
    let low = vec3(0.0, 0.0, -HEIGHT / 2.0);
    let mut stance = Stance::new(seat, body.pos + body.turn.apply(low), heading);
    stance.beat = round.tick;
    stance.tag = "roller";
    if roller.standing == Standing::Slipping {
        // They flail on the way down.
        stance.tilt = body.turn;
        stance.doing = Doing::Flies;
        stance.arms = Arms::Up;
        stance.beat = round.tick * 2;
        return stance;
    }
    // Their boots are on the bark, which goes by under them.
    let angle = roller.around;
    let bark = LOG_RADIUS * trig::cos(angle);
    let gap = (stance.feet.z - bark).clamp(0.0, 1.5);
    stance.ground = Ground::Bark {
        at: stance.feet - vec3(0.0, 0.0, gap),
        run: roller.trod,
        angle,
        radius: LOG_RADIUS,
    };
    stance.feet = vec3(body.pos.x, roller.trod, 0.0);
    // Arms go out the further from the top they are.
    if won {
        stance.arms = Arms::Up;
    } else if roller.level < 0.93 {
        stance.arms = Arms::Out;
    }
    stance
}

/// Where one who fell in is, and how many seconds ago that was.
fn went_in(round: &Logrolling, seat: usize) -> (Vec3, f32) {
    let roller = &round.rollers[seat];
    let since = match roller.standing {
        Standing::Wet { since, .. } => round.tick.saturating_sub(since) as f32 * DT,
        _ => 0.0,
    };
    // Thrown clear of the log, on the side they went in.
    let side = if roller.pos.y < 0.0 { -1.0 } else { 1.0 };
    let across = roller.pos.x.clamp(-LOG_LENGTH * 0.62, LOG_LENGTH * 0.62);
    let far = roller.pos.y.abs().max(LOG_RADIUS + 10.0) + (since * 9.0).min(16.0);
    (vec3(across, side * far, WATER), since)
}

fn draw_roller(round: &Logrolling, seat: usize, d: &mut DrawList) {
    let roller = &round.rollers[seat];
    let toy = |d: &mut DrawList| round.bodies[seat].draw(d, &stance(round, seat));
    if let Standing::Wet { since, .. } = roller.standing {
        // A splash, then a head that bobs up and drifts.
        let (at, ago) = went_in(round, seat);
        fx::splash(d, at, round.tick.saturating_sub(since), seat as u32);
        if ago > 0.2 {
            toy(d);
            fx::wake(d, at, round.tick, seat as u32);
        }
        return;
    }
    if seat == 0
        && roller.standing == Standing::Up
        && let Some(body) = round.physics.body(roller_id(seat))
    {
        let feet = body.pos - vec3(0.0, 0.0, HEIGHT / 2.0 - 0.4);
        // It lies on the bark, which slopes across the log.
        let lean = trig::atan2(-body.pos.y, body.pos.z - HEIGHT / 2.0);
        d.solid("ring", feet)
            .orient(Turn3::about(vec3(1.0, 0.0, 0.0), lean))
            .no_shadow()
            .shine(0.8)
            .tag("ring", 0);
    }
    toy(d);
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

fn draw_hud(round: &Logrolling, tuning: &Tuning, camera: Camera3, d: &mut DrawList) {
    let dry: Vec<bool> = round.rollers.iter().map(Roller::is_dry).collect();
    hud::colors(&round.wins, &dry, d);
    if let Some(text) = banner(round, tuning) {
        hud::banner(d, &text);
    }
    let new_here = round.phase == Phase::Ready
        || round.phase == Phase::Rolling && round.phase_tick < steps(3.0);
    if let Some(body) = round.physics.body(roller_id(0)).filter(|_| new_here) {
        hud::you(camera, body.pos + vec3(0.0, 0.0, HEIGHT * 0.5 + 8.0), d);
    }
    if let Some(place) = round.rollers[0].place()
        && round.phase == Phase::Rolling
    {
        let text = format!("YOU'RE IN, {} OF {SEATS}", hud::ordinal(place));
        hud::said(d, 61.0, &text, ("place", 0));
    }
    match round.offer() {
        Some(again) => hud::offers(again, d),
        None => hud::foot(
            "RUN AGAINST THE ROLL, OR YOU FALL IN",
            "UP AND DOWN RUN   LEFT AND RIGHT WALK",
            new_here,
            d,
        ),
    }
}
