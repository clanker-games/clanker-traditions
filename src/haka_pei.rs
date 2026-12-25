//! Haka pei: eight sleds of two banana trunks go down a volcano at once, with
//! no brakes. Lean to steer, hop the gullies, keep to the wet grass, and shake
//! too much and you are off. Whoever gets farthest wins.
//!
//! A sled is a place down the slope, `down`, and across it, `across`. The
//! camera is behind it, so down the slope is away: world y is `-down`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Doing, Stance};
use crate::fx::{self, chance};
use crate::hud::{self, Words};
use crate::look::{COLORS, COOL, CORNERS, INK, INK_DARK, LIGHT, WARM};
use crate::party::{Event, Keys, Party, Phase, Play};
use crate::{CANVAS_SIZE, SEATS, Tuning, steps};

/// Half as wide as the slope.
pub const HALF: f32 = 150.0;
/// The slope as (down, grade): it is straight between two of them.
const GRADES: [(f32, f32); 6] = [
    (0.0, 0.3),
    (90.0, 0.35),
    (260.0, 0.75),
    (3500.0, 0.75),
    (4000.0, 0.0),
    (9000.0, 0.0),
];
/// Where the slope is level again and the last of the speed runs out.
pub const FOOT: f32 = 4000.0;
const SLED: Vec2 = vec2(15.0, 34.0);
const PATCHES: [&str; 3] = ["patch_0", "patch_1", "patch_2"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HakaPeiTuning {
    pub pull: f32,
    pub drag: f32,
    pub drag_wet: f32,
    pub rub: f32,
    pub lean: f32,
    pub hop: f32,
    pub gully_shake: f32,
    pub gully_slow: f32,
    pub rock_shake: f32,
    pub rock_slow: f32,
    pub bump_shake: f32,
    pub steady: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Riding {
    On,
    /// Off the sled since a tick.
    Off {
        since: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sled {
    pub down: f32,
    pub across: f32,
    pub speed: f32,
    pub drift: f32,
    /// Over the ground, and how fast it rises.
    pub up: f32,
    pub rise: f32,
    /// At 1 the rider is off.
    pub shake: f32,
    pub lean: f32,
    pub riding: Riding,
    /// At rest, for good.
    pub still: bool,
    /// The next gully it has not come to.
    pub gully: usize,
    /// Ticks for which a rock it hit cannot be hit again.
    pub spared: u32,
}

/// A strip of wet grass, on which a sled hardly rubs.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chute {
    pub from: f32,
    pub to: f32,
    pub across: f32,
    /// How far across it has gone by its end.
    pub bend: f32,
}

pub const CHUTE_HALF: f32 = 17.0;

impl Chute {
    pub fn middle(&self, down: f32) -> Option<f32> {
        (self.from..self.to)
            .contains(&down)
            .then(|| self.across + self.bend * (down - self.from) / (self.to - self.from))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HakaPei {
    pub party: Party,
    pub sleds: Vec<Sled>,
    /// Rocks as (across, down), in order down the slope.
    pub rocks: Vec<Vec2>,
    pub gullies: Vec<f32>,
    pub chutes: Vec<Chute>,
    /// What the camera follows: across and down.
    pub eye: Vec2,
}

/// The slope's grade: how far it falls for each unit down.
pub fn grade(down: f32) -> f32 {
    for two in GRADES.windows(2) {
        let ((from, a), (to, b)) = (two[0], two[1]);
        if down < to {
            return a + (b - a) * ((down - from) / (to - from)).max(0.0);
        }
    }
    0.0
}

/// The height of the ground.
pub fn height(down: f32) -> f32 {
    let mut high = 0.0;
    for two in GRADES.windows(2) {
        let ((from, a), (to, b)) = (two[0], two[1]);
        let went = down.clamp(from, to) - from;
        high -= went * a + (b - a) * went * went / (2.0 * (to - from));
        if down <= to {
            break;
        }
    }
    high
}

fn world(across: f32, down: f32, up: f32) -> Vec3 {
    vec3(across, -down, height(down) + up)
}

/// The turn that lays a thing on the slope.
fn lying(down: f32) -> Turn3 {
    Turn3::about(vec3(1.0, 0.0, 0.0), trig::atan(grade(down)))
}

impl HakaPei {
    pub fn new(seed: u64, tuning: &Tuning) -> HakaPei {
        let mut round = HakaPei {
            party: Party::new(seed),
            sleds: Vec::new(),
            rocks: Vec::new(),
            gullies: Vec::new(),
            chutes: Vec::new(),
            eye: Vec2::ZERO,
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    fn lay_course(&mut self) {
        let rng = &mut self.party.rng;
        self.gullies.clear();
        let mut down = 620.0;
        while down < FOOT - 420.0 {
            self.gullies.push(down);
            down += rng.range_f32(400.0, 620.0);
        }
        self.chutes.clear();
        let mut down = 300.0;
        while down < FOOT - 200.0 {
            let long = rng.range_f32(260.0, 460.0);
            let across = rng.range_f32(-115.0, 115.0);
            let bend = rng.range_f32(-70.0, 70.0);
            let bend = (across + bend).clamp(-120.0, 120.0) - across;
            self.chutes.push(Chute {
                from: down,
                to: down + long,
                across,
                bend,
            });
            down += long * rng.range_f32(0.3, 0.6);
        }
        self.rocks.clear();
        let mut down = 480.0;
        while down < FOOT - 60.0 {
            let at = vec2(rng.range_f32(-HALF + 14.0, HALF - 14.0), down);
            let clear = self.gullies.iter().all(|gully| (gully - down).abs() > 60.0);
            if clear {
                self.rocks.push(at);
            }
            down += rng.range_f32(38.0, 110.0);
        }
    }

    fn wet(&self, across: f32, down: f32) -> bool {
        self.chutes.iter().any(|chute| {
            chute
                .middle(down)
                .is_some_and(|middle| (across - middle).abs() < CHUTE_HALF)
        })
    }

    fn slide(&mut self, tuning: &Tuning, seat: usize, events: &mut Vec<Event>) {
        let rules = &tuning.haka_pei;
        let keys = self.party.keys[seat];
        let pressed = self.party.pressed[seat];
        let tick = self.party.tick;
        let wet = self.wet(self.sleds[seat].across, self.sleds[seat].down);
        let sled = &mut self.sleds[seat];
        let grounded = sled.up <= 0.0;
        let on = sled.riding == Riding::On;
        let steep = grade(sled.down);

        let drag = if wet && grounded {
            rules.drag_wet
        } else {
            rules.drag
        };
        let rub = if grounded {
            rules.rub * (1.0 - steep).max(0.2)
        } else {
            0.0
        };
        let gains = if on {
            rules.pull * steep - drag * sled.speed - rub
        } else {
            // A rider with no sled rolls to a stop.
            -1.2 * sled.speed - 30.0
        };
        sled.speed = (sled.speed + gains * DT).max(0.0);

        // Leaning drifts the sled, more the faster it goes.
        let want = if on && grounded { keys.x() } else { 0.0 };
        sled.lean += (want - sled.lean) * (9.0 * DT);
        let bite = (sled.speed / 120.0).min(1.0);
        sled.drift += (want * rules.lean * bite - sled.drift * 2.6) * DT;
        if on && grounded && pressed.a && sled.speed > 20.0 {
            sled.rise = rules.hop;
            sled.up = 0.01;
            events.push(Event::Jumped { seat });
        }
        sled.across += sled.drift * DT;
        sled.down += sled.speed * DT;
        if sled.up > 0.0 {
            sled.rise -= 420.0 * DT;
            sled.up += sled.rise * DT;
            if sled.up <= 0.0 {
                (sled.up, sled.rise) = (0.0, 0.0);
                sled.shake += 0.05;
            }
        }
        // The banks turn a sled back.
        let edge = HALF - SLED.x / 2.0;
        if sled.across.abs() > edge {
            sled.across = sled.across.clamp(-edge, edge);
            sled.shake += sled.drift.abs() * 0.0016;
            sled.drift *= -0.5;
        }

        sled.spared = sled.spared.saturating_sub(1);
        if on {
            while (self.gullies.get(sled.gully)).is_some_and(|&gully| sled.down >= gully) {
                sled.gully += 1;
                if sled.up <= 1.0 {
                    sled.shake += rules.gully_shake;
                    sled.speed *= rules.gully_slow;
                    sled.rise = 45.0;
                    sled.up = 0.02;
                    events.push(Event::Stumbled { seat });
                }
            }
            let nose = sled.down + SLED.y / 2.0;
            for rock in &self.rocks {
                let hit = (rock.y - nose).abs() < 9.0 && (rock.x - sled.across).abs() < 15.0;
                if hit && sled.up < 9.0 && sled.spared == 0 {
                    // Full on it is worse than a graze.
                    let full = 1.0 - (rock.x - sled.across).abs() / 30.0;
                    sled.shake += rules.rock_shake * full * (0.4 + sled.speed / 330.0);
                    sled.speed *= rules.rock_slow;
                    sled.drift += if rock.x > sled.across { -60.0 } else { 60.0 };
                    sled.spared = steps(0.5);
                    events.push(Event::Bumped { seat, other: seat });
                }
            }
            sled.shake = (sled.shake - rules.steady * DT).max(0.0);
            if sled.shake >= 1.0 {
                sled.riding = Riding::Off { since: tick };
                sled.rise = 70.0;
                sled.up = 0.02;
                self.party.out(seat, events);
                return;
            }
        }
        let slow = if on { 4.0 } else { 9.0 };
        let begun = sled.down > 300.0 || self.party.phase_tick > steps(6.0);
        if begun && sled.speed < slow && sled.up <= 0.0 {
            sled.speed = 0.0;
            sled.drift = 0.0;
            sled.still = true;
        }
    }

    /// Sleds that touch push each other over, or on.
    fn bump(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        for one in 0..SEATS {
            for other in one + 1..SEATS {
                let (a, b) = crate::walker::two(&mut self.sleds, one, other);
                if a.riding != Riding::On || b.riding != Riding::On || a.still || b.still {
                    continue;
                }
                let (dx, dy) = (b.across - a.across, b.down - a.down);
                let (lap_x, lap_y) = (SLED.x - dx.abs(), SLED.y - dy.abs());
                if lap_x <= 0.0 || lap_y <= 0.0 || (a.up - b.up).abs() > 8.0 {
                    continue;
                }
                let met = if lap_x < lap_y * 0.6 {
                    let way = if dx >= 0.0 { 1.0 } else { -1.0 };
                    a.across -= way * lap_x / 2.0;
                    b.across += way * lap_x / 2.0;
                    let closing = ((a.drift - b.drift) * way).max(0.0);
                    a.drift -= way * closing * 0.8;
                    b.drift += way * closing * 0.8;
                    // The one who is run into shakes the most, once the field
                    // has had time to spread out.
                    let room = ((a.down - 300.0) / 400.0).clamp(0.0, 1.0);
                    let to = closing * tuning.haka_pei.bump_shake * room;
                    let a_ran = a.drift.abs() < b.drift.abs();
                    a.shake += if a_ran { to * 0.4 } else { to };
                    b.shake += if a_ran { to } else { to * 0.4 };
                    closing
                } else {
                    let way = if dy >= 0.0 { 1.0 } else { -1.0 };
                    a.down -= way * lap_y / 2.0;
                    b.down += way * lap_y / 2.0;
                    let closing = ((a.speed - b.speed) * way).max(0.0);
                    a.speed -= way * closing * 0.5;
                    b.speed += way * closing * 0.5;
                    closing
                };
                if met > 25.0 {
                    events.push(Event::Bumped { seat: one, other });
                }
            }
        }
    }

    /// The seat that is farthest down, of those that `may` be looked at.
    fn farthest(&self, may: impl Fn(&Sled) -> bool) -> Option<usize> {
        (0..SEATS)
            .filter(|&seat| may(&self.sleds[seat]))
            .max_by(|&a, &b| self.sleds[a].down.total_cmp(&self.sleds[b].down))
    }

    pub fn camera(&self) -> Camera3 {
        let Vec2 { x, y } = self.eye;
        let at = world(x * 0.85, y + 60.0, 6.0);
        let from = world(x * 0.7, y, 0.0) + vec3(0.0, 92.0, 74.0 + 40.0 * grade(y));
        Camera3::look(from, at)
    }
}

impl Play for HakaPei {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, _tuning: &Tuning) {
        self.lay_course();
        self.sleds.clear();
        for seat in 0..SEATS {
            let spot = (seat * 3 + self.party.go as usize + 2) % SEATS;
            self.sleds.push(Sled {
                down: 30.0,
                across: (spot as f32 - 3.5) * 36.0,
                speed: 0.0,
                drift: 0.0,
                up: 0.0,
                rise: 0.0,
                shake: 0.0,
                lean: 0.0,
                riding: Riding::On,
                still: false,
                gully: 0,
                spared: 0,
            });
        }
        self.eye = vec2(self.sleds[0].across, self.sleds[0].down);
    }

    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys {
        let sled = self.sleds[seat].clone();
        let mut keys = self.party.keys[seat];
        keys.a = false;
        // A hop is timed by the step, a little off, and forgotten at times.
        if let Some(&gully) = self.gullies.get(sled.gully) {
            let mind = self.party.minds[seat].clone();
            if mind.mark.x != gully {
                let off = self.party.between(seat, 0.05, 0.17);
                let forgets = self.party.between(seat, 0.03, 0.3);
                let rng = &mut self.party.rng;
                let late = if rng.chance(forgets) {
                    -9.0
                } else {
                    0.2 + rng.range_f32(-off, off)
                };
                self.party.minds[seat].mark = vec2(gully, late);
            }
            let ahead = (gully - sled.down) / sled.speed.max(30.0);
            let lead = self.party.minds[seat].mark.y;
            keys.a = ahead < lead && !self.party.keys[seat].a;
        }
        if !self.party.looks(seat, 0.1, 0.3) {
            return keys;
        }
        // Where across the slope the next second is best.
        let blur = self.party.between(seat, 3.0, 16.0);
        let blur = self.party.rng.range_f32(-blur, blur);
        let (mut best, mut least) = (sled.across, f32::MAX);
        let sight = sled.speed.max(60.0) * 1.3;
        for step in 0..19 {
            let across = (step as f32 - 9.0) * 15.0;
            let reach = (across - sled.across).abs();
            let mut cost = reach * 0.35;
            for rock in &self.rocks {
                let ahead = rock.y - sled.down;
                if (0.0..sight).contains(&ahead) {
                    // Where the sled will be as it comes to the rock.
                    let then = ahead / sled.speed.max(60.0);
                    let moved = (across - sled.across).clamp(-70.0 * then, 70.0 * then);
                    let miss = (rock.x - (sled.across + moved)).abs();
                    cost += (26.0 - miss).max(0.0) * 7.0;
                }
            }
            // Someone right there is in the way.
            for (other, rival) in self.sleds.iter().enumerate() {
                let near = (rival.down - sled.down).abs() < 60.0;
                if other != seat && near && !rival.still {
                    cost += (24.0 - (rival.across - across).abs()).max(0.0) * 2.6;
                }
            }
            let soon = sled.down + sled.speed * (0.25 + reach / 90.0);
            if self.wet(across, soon) {
                cost -= 55.0;
            }
            if self.wet(across, soon + sled.speed * 0.6) {
                cost -= 30.0;
            }
            if cost < least {
                (best, least) = (across, cost);
            }
        }
        let going = sled.across + sled.drift * 0.35 + blur;
        let _ = tuning;
        keys.left = going > best + 6.0;
        keys.right = going < best - 6.0;
        keys
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        if self.party.playing() && self.party.phase_tick == 0 {
            // Friends give everyone a push.
            self.sleds.iter_mut().for_each(|sled| sled.speed = 70.0);
        }
        if self.party.phase != Phase::Ready {
            for seat in 0..SEATS {
                if !self.sleds[seat].still {
                    self.slide(tuning, seat, events);
                }
            }
            self.bump(tuning, events);
            if self.party.playing() && self.sleds.iter().all(|sled| sled.still) {
                let winner = self.farthest(|_| true).into_iter().collect();
                self.party.win(winner, events);
            }
        }
        // The camera is with the person while they move, then with whoever is
        // in front.
        let follow = match self.sleds[0].riding {
            _ if self.party.phase == Phase::Over => self.farthest(|_| true),
            Riding::On if !self.sleds[0].still => Some(0),
            Riding::Off { since } if self.party.tick < since + steps(1.2) => Some(0),
            _ => self
                .farthest(|sled| sled.riding == Riding::On && !sled.still)
                .or(self.farthest(|_| true)),
        };
        if let Some(sled) = follow.map(|seat| &self.sleds[seat]) {
            let to = vec2(sled.across, sled.down);
            let off = to - self.eye;
            // It keeps up down the slope, and drifts across.
            let far = off.length() > 80.0;
            let rate = if far { 0.06 } else { 0.35 };
            self.eye += vec2(off.x * 0.08, off.y * rate);
        }
    }

    fn stance(&self, _tuning: &Tuning, seat: usize) -> Stance {
        let sled = &self.sleds[seat];
        let forward = -std::f32::consts::FRAC_PI_2;
        let at = world(sled.across, sled.down, sled.up);
        let mut stance = Stance::new(seat, at, forward);
        stance.beat = self.party.tick;
        if sled.riding == Riding::On {
            // Feet first, leaning back.
            stance.tilt = self.turn(seat);
            stance.doing = Doing::Rides {
                top: 7.4,
                lean: sled.lean,
                shake: sled.shake.min(1.0),
                up: sled.up,
            };
        } else if sled.still {
            // Sitting where they stopped.
            stance.tilt = lying(sled.down);
            stance.doing = Doing::Sits;
        } else {
            stance.tilt = lying(sled.down);
            stance.doing = Doing::Rolls;
            stance.arms = Arms::Out;
        }
        if self.party.phase == Phase::Over && self.party.winners.contains(&seat) {
            stance.arms = Arms::Up;
        }
        stance
    }

    fn is_in(&self, seat: usize) -> bool {
        self.sleds[seat].riding == Riding::On
    }

    fn check(&self) -> Result<(), String> {
        for (seat, sled) in self.sleds.iter().enumerate() {
            if sled.across.abs() > HALF || !(0.0..8000.0).contains(&sled.down) {
                return Err(format!("sled {seat} left the slope: {sled:?}"));
            }
        }
        Ok(())
    }

    fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        let camera = self.camera();
        d.clear(HORIZON);
        d.scene(camera)
            .light(LIGHT)
            .shadows(300.0)
            .soft()
            .baked(CORNERS)
            .tint(WARM, COOL)
            .haze(AIR.with_alpha(110), 520.0, 2600.0)
            .sky(SKY, HORIZON);
        self.draw_slope(d);
        for seat in 0..SEATS {
            self.draw_sled(seat, tuning, d);
        }
        if self.party.phase == Phase::Over
            && let Some(&seat) = self.party.winners.first()
        {
            let sled = &self.sleds[seat];
            let at = world(sled.across, sled.down, 20.0);
            fx::confetti(d, self.party.phase_tick, at, 90.0);
        }
        d.end_scene();
        // How far it is, past the foot of the slope.
        for mark in 0..14 {
            let down = FOOT + mark as f32 * 80.0;
            if (self.eye.y..self.eye.y + 420.0).contains(&down)
                && let Some(at) = camera.project(world(-HALF - 12.0, down, 4.0), CANVAS_SIZE)
            {
                let text = format!("{} M", (down / 16.0) as u32);
                hud::written(
                    d,
                    vec2(at.x - 72.0, at.y - 16.0),
                    &text,
                    2,
                    INK,
                    ("mark", 0),
                );
            }
        }
        let me = &self.sleds[0];
        // How near you are to coming off.
        if me.riding == Riding::On && self.party.playing() {
            let (x, y) = (CANVAS_SIZE.0 as f32 / 2.0 - 60.0, 290.0);
            d.rect(Rect::new(x - 2.0, y - 2.0, 204.0, 18.0), INK_DARK)
                .tag("shake", 0);
            let color = if me.shake > 0.6 {
                Color::hex(0xe2483d)
            } else {
                Color::hex(0xf2c230)
            };
            d.rect(Rect::new(x, y, 200.0 * me.shake.min(1.0), 14.0), color)
                .tag("shake", 1);
            hud::written(d, vec2(x - 90.0, y), "SHAKE", 2, INK, ("shake", 2));
        }
        let place = 1
            + (self.sleds.iter())
                .filter(|sled| sled.down > me.down)
                .count() as u32;
        let words = Words {
            go: "GO!",
            how: "HOP THE GULLIES. DARK GRASS IS FAST",
            keys: "LEFT AND RIGHT LEAN   {a}: HOP",
            line: Some(format!(
                "{} M   {}",
                (me.down / 16.0) as u32,
                hud::ordinal(place)
            )),
            won: (self.party.winners.first()).map(|&seat| {
                let far = (self.sleds[seat].down / 16.0) as u32;
                match seat {
                    0 => format!("YOU WENT FARTHEST: {far} M"),
                    _ => format!("{} WENT FARTHEST: {far} M", COLORS[seat].1),
                }
            }),
            you: Some(world(me.across, me.down, 26.0)),
            out: Some(format!("OFF AT {} M", (me.down / 16.0) as u32)),
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x3f8fe8);
const HORIZON: Color = Color::hex(0xcfeaf6);
const SEA: Color = Color::hex(0x0b7cbc);
const AIR: Color = Color::hex(0x8fd4f0);
/// The palette's own green, so that the light takes it along the ramp.
const GRASS: Color = Color::hex(0x5b9647);
const WET: Color = Color::hex(0x23735c);
const WET_TOO: Color = Color::hex(0x2c8468);
const EARTH: Color = Color::hex(0xa8683c);
const DITCH: Color = Color::hex(0x4a2c32);

impl HakaPei {
    fn draw_slope(&self, d: &mut DrawList) {
        let tick = self.party.tick as f32;
        self.draw_far(d);
        let long = 60.0;
        let first = ((self.eye.y - 160.0) / long).floor().max(-2.0) as i32;
        for piece in first..first + 26 {
            let from = piece as f32 * long;
            if from > FOOT + 1100.0 {
                break;
            }
            let id = piece.unsigned_abs();
            let middle = from + long / 2.0;
            let turn = lying(middle.max(0.0));
            let stretch = long * (1.0 + grade(middle.max(0.0)).powi(2)).sqrt() + 5.0;
            let under = turn.apply(vec3(0.0, 0.0, -5.0));
            let at = world(0.0, middle, 0.0);
            d.block(at + under, vec3(1500.0, stretch, 10.0), GRASS)
                .orient(turn)
                .no_shadow()
                .tag("slope", id);
            // Patches of grass, on the way and past the walls.
            for patch in 0..5u32 {
                let own = id * 5 + patch;
                let across =
                    (chance(own) * 2.0 - 1.0) * if patch < 3 { HALF - 26.0 } else { 620.0 };
                let down = from + chance(own + 400) * long;
                let turn = lying(down.max(0.0)) * Turn3::about_z(chance(own + 90) * 6.0);
                d.solid(PATCHES[own as usize % 3], world(across, down, -0.1))
                    .orient(turn)
                    .scale(0.7 + chance(own + 7) * 0.7)
                    .no_shadow()
                    .tag("patch", own);
            }
            for side in [-1.0f32, 1.0] {
                let beside = id * 2 + u32::from(side > 0.0);
                // A dry wall of lava stones along the edge.
                let half_way = if side > 0.0 {
                    0.0
                } else {
                    std::f32::consts::PI
                };
                d.solid("lava_wall", world(side * (HALF + 16.0), middle, 1.0))
                    .orient(turn * Turn3::about_z(half_way))
                    .no_shadow()
                    .tag("bank", beside);
                // What grows and stands behind it.
                let far = chance(beside + 31);
                let place = world(side * (HALF + 62.0 + far * 190.0), middle, -1.0);
                match beside % 5 {
                    0 | 3 => d
                        .solid("banana", place)
                        .turn(far * 6.0)
                        .scale(1.1 + far * 0.5)
                        .no_shadow()
                        .tag("banana", beside),
                    1 => d
                        .solid("lava_rock", place)
                        .turn(far * 6.0)
                        .scale(1.3 + far * 2.4)
                        .no_shadow()
                        .tag("boulder", beside),
                    _ => {}
                }
                if piece % 3 == 0 {
                    let sway = trig::sin(tick * 0.07 + beside as f32) * 0.3;
                    d.solid(
                        ["pennant_0", "pennant_1"][(piece / 3).unsigned_abs() as usize % 2],
                        world(side * (HALF + 16.0), middle, 9.0),
                    )
                    .turn(
                        sway + if side > 0.0 {
                            std::f32::consts::PI
                        } else {
                            0.0
                        },
                    )
                    .no_shadow()
                    .tag("pennant", beside);
                }
            }
        }
        // Tufts and flowers, which go by the faster the faster you go.
        let near = ((self.eye.y - 60.0) / 9.0).max(0.0) as u32;
        for tuft in near..near + 72 {
            let down = tuft as f32 * 9.0;
            let across = (chance(tuft) * 2.0 - 1.0) * (HALF - 6.0);
            let wet = self.wet(across, down);
            let name = match tuft % 9 {
                _ if wet => "tuft_wet",
                4 => "flower_a",
                7 => "flower_b",
                1 | 3 | 8 => "tuft_b",
                _ => "tuft_a",
            };
            // Those far off are left out one by one.
            let size = (1.25 - (tuft - near) as f32 / 80.0).clamp(0.3, 1.0);
            d.solid(name, world(across, down, 0.0))
                .turn(tuft as f32)
                .scale(size)
                .no_shadow()
                .tag("tuft", tuft);
        }
        let shown = self.eye.y - 100.0..self.eye.y + 1300.0;
        for (id, chute) in self.chutes.iter().enumerate() {
            let pieces = 8;
            let each = (chute.to - chute.from) / pieces as f32;
            for piece in 0..pieces {
                let down = chute.from + (piece as f32 + 0.5) * each;
                let Some(middle) = chute.middle(down).filter(|_| shown.contains(&down)) else {
                    continue;
                };
                let turn =
                    lying(down) * Turn3::about_z(trig::atan(chute.bend / (chute.to - chute.from)));
                let stretch = each * (1.0 + grade(down).powi(2)).sqrt() + 5.0;
                let lift = id as f32 % 2.0 * 0.2;
                for (wide, high, color) in [
                    (CHUTE_HALF * 2.0, 1.6, WET),
                    (CHUTE_HALF * 1.3, 2.0, WET_TOO),
                ] {
                    d.block(
                        world(middle, down, 0.0),
                        vec3(wide, stretch, high + lift),
                        color,
                    )
                    .orient(turn)
                    .no_shadow()
                    .tag("wet", id as u32);
                }
                // Streaks of water run down it.
                for streak in 0..3u32 {
                    let own = id as u32 * 97 + piece as u32 * 3 + streak;
                    let run = (chance(own) + tick * 0.016).fract();
                    let at = chute.from + (piece as f32 + run) * each;
                    let Some(center) = chute.middle(at) else {
                        continue;
                    };
                    let across = center + (chance(own + 5) * 2.0 - 1.0) * CHUTE_HALF * 0.75;
                    d.solid("shine_a", world(across, at, 1.0))
                        .orient(turn)
                        .no_shadow()
                        .tag("wet", id as u32);
                }
            }
        }
        for (id, &gully) in self.gullies.iter().enumerate() {
            if !shown.contains(&gully) {
                continue;
            }
            let turn = lying(gully);
            for (deep, high, color) in [(17.0, 2.6, EARTH), (9.0, 3.4, DITCH)] {
                d.block(world(0.0, gully, 0.0), vec3(HALF * 2.0, deep, high), color)
                    .orient(turn)
                    .no_shadow()
                    .tag("gully", id as u32);
            }
            // Stones along its lip, so it is seen from far off.
            for stone in 0..26u32 {
                let own = id as u32 * 31 + stone;
                let across = (stone as f32 - 12.5) * 11.6 + chance(own) * 6.0;
                let lip = if stone % 2 == 0 { 8.6 } else { -8.6 };
                d.solid("lava_rock", world(across, gully + lip, 0.4))
                    .turn(own as f32)
                    .scale(0.2 + chance(own + 3) * 0.16)
                    .no_shadow()
                    .tag("gully", id as u32);
            }
        }
        for (id, rock) in self.rocks.iter().enumerate() {
            if shown.contains(&rock.y) {
                d.solid("lava_rock", world(rock.x, rock.y, -1.0))
                    .turn(id as f32 * 1.7)
                    .scale(1.15)
                    .tag("rock", id as u32);
            }
        }
        // Lines across the level ground, to see who is ahead.
        for mark in 0..14 {
            let down = FOOT + mark as f32 * 80.0;
            if shown.contains(&down) {
                d.block(world(0.0, down, 0.0), vec3(HALF * 2.0, 3.4, 1.4), INK)
                    .no_shadow()
                    .tag("line", mark);
                for (row, side) in [(0u32, -1.0f32), (1, 1.0)] {
                    let at = world(side * (HALF - 3.0), down, 0.0);
                    d.solid(["pennant_0", "pennant_1"][mark as usize % 2], at)
                        .turn(if side > 0.0 {
                            std::f32::consts::PI
                        } else {
                            0.0
                        })
                        .scale(0.7)
                        .tag("pennant", 900 + mark * 2 + row);
                }
            }
        }
        // Those who came to see it, at the top and all along the foot.
        if self.eye.y < 500.0 || self.eye.y > FOOT - 900.0 {
            let begins = if self.eye.y < 500.0 {
                40.0
            } else {
                FOOT - 40.0
            };
            let fans = (0..32u32).map(|one| {
                let side = if one % 2 == 0 { -1.0 } else { 1.0 };
                let down = begins + (one / 2) as f32 * if begins < 100.0 { 13.0 } else { 46.0 };
                let back = 40.0 + (one % 3) as f32 * 11.0;
                let facing = if side < 0.0 { 0.3 } else { 2.8 };
                (world(side * (HALF + back), down, 1.0), facing)
            });
            fx::crowd(d, self.party.tick, self.party.phase == Phase::Over, fans);
        }
    }

    /// The sea with its islets, the clouds, and the crater behind it all.
    fn draw_far(&self, d: &mut DrawList) {
        let sea = height(FOOT) - 50.0;
        d.block(
            vec3(0.0, -21500.0, sea - 10.0),
            vec3(50000.0, 40000.0, 20.0),
            SEA,
        )
        .no_shadow()
        .tag("sea", 0);
        // They keep their distance: nothing far off comes nearer in one run.
        let ahead = -self.eye.y - 1300.0;
        let level = height(self.eye.y) - 190.0;
        for (id, (name, across, on, scale)) in [
            ("islet_a", 330.0, 60.0, 2.0),
            ("islet_b", 520.0, 90.0, 1.7),
            ("islet_b", -620.0, 40.0, 1.5),
        ]
        .into_iter()
        .enumerate()
        {
            d.solid(
                name,
                vec3(across - self.eye.x * 0.2, ahead - on, level - 40.0),
            )
            .scale(scale)
            .no_shadow()
            .tag("islet", id as u32);
        }
        for cap in 0..70u32 {
            let far = 380.0 + chance(cap) * 2600.0;
            let across = (chance(cap + 80) * 2.0 - 1.0) * far * 1.1;
            d.solid("foam_1", vec3(across, -self.eye.y - far, level - 40.0))
                .turn(1.57 + chance(cap + 9) * 0.3)
                .scale(0.9 + far / 700.0)
                .no_shadow()
                .tag("sea", cap);
        }
        for (id, (across, up, name)) in [
            (-560.0, 330.0, "cloud_a"),
            (-90.0, 420.0, "cloud_b"),
            (430.0, 300.0, "cloud_a"),
            (790.0, 440.0, "cloud_b"),
        ]
        .into_iter()
        .enumerate()
        {
            let drift = self.party.tick as f32 * 0.03;
            d.solid(
                name,
                vec3(
                    across + drift,
                    ahead - 100.0,
                    height(self.eye.y) + up - 330.0,
                ),
            )
            .scale(1.9)
            .no_shadow()
            .shine(0.55)
            .tag("cloud", id as u32);
        }
    }

    /// The turn of a sled on the slope.
    fn turn(&self, seat: usize) -> Turn3 {
        let sled = &self.sleds[seat];
        let tick = self.party.tick as f32;
        let shiver = trig::sin(tick * 1.1 + seat as f32) * sled.shake * 0.16;
        lying(sled.down)
            * Turn3::about_z(sled.drift * 0.0028)
            * Turn3::about(vec3(0.0, 1.0, 0.0), sled.lean * 0.28 + shiver)
    }

    fn draw_sled(&self, seat: usize, tuning: &Tuning, d: &mut DrawList) {
        let sled = &self.sleds[seat];
        if (sled.down - self.eye.y) < -140.0 {
            return;
        }
        let off = sled.riding != Riding::On;
        let at = world(sled.across, sled.down, sled.up);
        let at = if off { at + vec3(18.0, 8.0, 0.0) } else { at };
        d.solid("sled", at)
            .orient(self.turn(seat))
            .tag("sled", seat as u32);
        if seat == 0 && !off {
            d.solid("ring", world(sled.across, sled.down, 1.6))
                .orient(lying(sled.down))
                .scale(1.9)
                .no_shadow()
                .shine(0.8)
                .tag("ring", 0);
        }
        self.party.bodies[seat].draw(d, &self.stance(tuning, seat));
        // Earth, or water off the wet grass, thrown up behind.
        let going = !sled.still && sled.up < 1.0 && self.party.phase != Phase::Ready;
        if going && sled.speed > 40.0 {
            let wet = self.wet(sled.across, sled.down);
            let (name, size) = if wet { ("drop", 2.3) } else { ("dust", 2.4) };
            for puff in 0..5u32 {
                let own = seat as u32 * 7 + puff;
                let since = self.party.tick + puff * 5 + own * 3;
                let age = (since % 25) as f32 / 25.0;
                let side = if puff % 2 == 0 { -1.0 } else { 1.0 };
                let across = sled.across + side * (7.0 + age * 12.0 * chance(since / 25 + own));
                let place = world(
                    across,
                    sled.down - 14.0 - age * 26.0,
                    2.0 + age * 9.0 * (1.6 - age),
                );
                d.solid(name, place)
                    .scale((size * (sled.speed / 160.0).min(1.4) * (1.0 - age)).max(0.05))
                    .no_shadow()
                    .tag("fx", own);
            }
        }
    }
}
