//! Haka pei: eight sleds of two banana trunks go down a volcano at once, with
//! no brakes. Lean to steer, hop the gullies, keep to the wet grass, and shake
//! too much and you are off. Whoever gets farthest wins.
//!
//! A sled is a place down the slope, `down`, and across it, `across`. The
//! camera is behind it, so down the slope is away: world y is `-down`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Arms, Figure, stick};
use crate::hud::{self, Words};
use crate::look::{COLORS, INK, INK_DARK};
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
            .light(vec3(-0.5, 0.35, 1.1))
            .shadows(260.0)
            .soft()
            .tint(Color::rgba(255, 214, 150, 44), Color::rgba(56, 84, 170, 40))
            .haze(HORIZON.with_alpha(210), 380.0, 1150.0)
            .sky(SKY, HORIZON);
        self.draw_slope(d);
        for seat in 0..SEATS {
            self.draw_sled(seat, d);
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
            keys: "LEFT AND RIGHT LEAN   {a} HOP",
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

const SKY: Color = Color::hex(0x4f92dc);
const HORIZON: Color = Color::hex(0xd7e8f2);
const SEA: Color = Color::hex(0x2f7fb0);
const GRASS: Color = Color::hex(0x8bb04c);
const GRASS_TOO: Color = Color::hex(0x7ea03f);
const TUFT: Color = Color::hex(0xa9c765);
const WET: Color = Color::hex(0x4c7f3a);
const EARTH: Color = Color::hex(0x7a4a34);
const LAVA: Color = Color::hex(0x4d3a3c);
const TRUNK: Color = Color::hex(0xb9b66a);
const TRUNK_END: Color = Color::hex(0xe8dfb0);

impl HakaPei {
    fn draw_slope(&self, d: &mut DrawList) {
        let long = 60.0;
        let first = ((self.eye.y - 160.0) / long).floor().max(-2.0) as i32;
        d.block(
            vec3(0.0, -FOOT - 21100.0, height(FOOT) - 60.0),
            vec3(50000.0, 40000.0, 20.0),
            SEA,
        )
        .no_shadow()
        .tag("sea", 0);
        for piece in first..first + 24 {
            let from = piece as f32 * long;
            if from > FOOT + 1100.0 {
                break;
            }
            let middle = from + long / 2.0;
            let turn = lying(middle.max(0.0));
            let stretch = long * (1.0 + grade(middle.max(0.0)).powi(2)).sqrt() + 1.5;
            let color = if piece % 2 == 0 { GRASS } else { GRASS_TOO };
            let under = turn.apply(vec3(0.0, 0.0, -5.0));
            let at = world(0.0, middle, 0.0);
            d.block(at + under, vec3(HALF * 2.0, stretch, 10.0), color)
                .orient(turn)
                .no_shadow()
                .tag("slope", piece.unsigned_abs());
            // Banks of old lava to each side, and rough land past them.
            for side in [-1.0f32, 1.0] {
                let bank = world(side * (HALF + 16.0), middle, 5.0);
                d.block(bank, vec3(32.0, stretch, 18.0), LAVA)
                    .orient(turn)
                    .no_shadow()
                    .tag("bank", piece.unsigned_abs());
                let land = world(side * (HALF + 330.0), middle, -3.0);
                d.block(land, vec3(600.0, stretch, 14.0), color)
                    .orient(turn)
                    .no_shadow()
                    .tag("land", piece.unsigned_abs());
                let seed = (piece * 37 + if side > 0.0 { 11 } else { 0 }).rem_euclid(29) as f32;
                d.solid(
                    "rock",
                    world(side * (HALF + 22.0 + seed * 7.0), middle + seed, 8.0),
                )
                .scale(1.1 + seed * 0.06)
                .turn(seed)
                .no_shadow()
                .tag("boulder", piece.unsigned_abs());
            }
        }
        // Tufts, which go by the faster the faster you go.
        let near = ((self.eye.y - 60.0) / 22.0).max(0.0) as i32;
        for tuft in near..near + 34 {
            let down = tuft as f32 * 22.0;
            let across = (tuft * 89 % 283) as f32 - 141.0;
            d.block(world(across, down, 1.0), vec3(5.0, 3.0, 5.0), TUFT)
                .turn(tuft as f32)
                .no_shadow()
                .tag("tuft", tuft.unsigned_abs());
        }
        let shown = self.eye.y - 100.0..self.eye.y + 1200.0;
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
                d.block(
                    world(middle, down, 0.0),
                    vec3(CHUTE_HALF * 2.0, stretch, 1.2 + id as f32 % 2.0 * 0.2),
                    WET,
                )
                .orient(turn)
                .no_shadow()
                .tag("wet", id as u32);
            }
        }
        for (id, &gully) in self.gullies.iter().enumerate() {
            if !shown.contains(&gully) {
                continue;
            }
            let turn = lying(gully);
            d.block(world(0.0, gully, 0.0), vec3(HALF * 2.0, 15.0, 2.4), EARTH)
                .orient(turn)
                .no_shadow()
                .tag("gully", id as u32);
            d.block(world(0.0, gully, 0.0), vec3(HALF * 2.0, 8.0, 3.2), LAVA)
                .orient(turn)
                .no_shadow()
                .tag("gully", id as u32);
        }
        for (id, rock) in self.rocks.iter().enumerate() {
            if shown.contains(&rock.y) {
                d.solid("rock", world(rock.x, rock.y, -1.0))
                    .turn(id as f32 * 1.7)
                    .scale(1.15)
                    .tag("rock", id as u32);
            }
        }
        // Lines across the level ground, to see who is ahead.
        for mark in 0..14 {
            let down = FOOT + mark as f32 * 80.0;
            if shown.contains(&down) {
                d.block(world(0.0, down, 0.0), vec3(HALF * 2.0, 3.0, 1.4), INK)
                    .no_shadow()
                    .tag("line", mark);
            }
        }
    }

    fn draw_sled(&self, seat: usize, d: &mut DrawList) {
        let sled = &self.sleds[seat];
        if (sled.down - self.eye.y) < -140.0 {
            return;
        }
        let tick = self.party.tick as f32;
        let laid = lying(sled.down);
        let shiver = trig::sin(tick * 1.1 + seat as f32) * sled.shake * 0.16;
        let turn = laid
            * Turn3::about_z(sled.drift * 0.0028)
            * Turn3::about(vec3(0.0, 1.0, 0.0), sled.lean * 0.28 + shiver);
        let off = sled.riding != Riding::On;
        let at = world(sled.across, sled.down, sled.up);
        let at = if off { at + vec3(18.0, 8.0, 0.0) } else { at };
        for side in [-1.0f32, 1.0] {
            let trunk = at + turn.apply(vec3(side * 4.2, 0.0, 3.6));
            let ahead = turn.apply(vec3(0.0, -SLED.y / 2.0, 0.0));
            stick(
                d,
                trunk - ahead,
                trunk + ahead,
                6.6,
                TRUNK,
                ("sled", seat as u32),
            );
            let end = ahead * 1.02;
            stick(
                d,
                trunk + ahead,
                trunk + end,
                6.0,
                TRUNK_END,
                ("sled", seat as u32),
            );
        }
        let forward = -std::f32::consts::FRAC_PI_2;
        let mut rider = Figure::new(seat, at, forward);
        if off {
            // Rolling, then sitting where they stopped.
            let since = match sled.riding {
                Riding::Off { since } if !sled.still => {
                    self.party.tick.saturating_sub(since) as f32
                }
                _ => 0.0,
            };
            let roll = Turn3::about(vec3(1.0, 0.0, 0.0), -since * 0.16);
            rider.feet = world(sled.across, sled.down, sled.up + 4.0);
            rider.turn = laid * roll * Turn3::about_z(forward);
            rider.arms = Arms::Out;
        } else {
            // Lying back, feet first.
            let back = Turn3::about(vec3(1.0, 0.0, 0.0), -0.95);
            rider.feet = at + turn.apply(vec3(0.0, -9.0, 5.5));
            rider.turn = turn * back * Turn3::about_z(forward);
            rider.arms = Arms::Out;
        }
        if seat == 0 && !off {
            d.solid("ring", world(sled.across, sled.down, 1.6))
                .orient(laid)
                .scale(1.9)
                .no_shadow()
                .shine(0.8)
                .tag("ring", 0);
        }
        rider.draw(d);
    }
}
