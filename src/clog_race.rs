//! The clog race: two teams of four, each with its feet in one pair of very
//! long wooden clogs. Everyone presses left, then right, on the beat, and hops
//! the bars together. Miss, and the whole team goes over like a plank.
//!
//! A team's beat is its own. Tight steps bring it on faster, and a slip slows
//! it. Teams go toward +x, yours in the lane nearer the camera.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{self, Arms, Doing, Stance, ring};
use crate::fx;
use crate::hud::{self, Words, written};
use crate::look::{COOL, CORNERS, INK, INK_DARK, LIGHT, PANEL, WARM};
use crate::party::{Event, Keys, Party, Phase, Play, mates, team};
use crate::scenery::{GATE, HOUSE_A, HOUSE_B, STREET};
use crate::{SEATS, Tuning, steps};

/// The track.
pub const LONG: f32 = 1300.0;
const BARS: [f32; 6] = [250.0, 450.0, 620.0, 800.0, 960.0, 1130.0];
const MATES: usize = SEATS / 2;
/// From one foot strap to the next.
const STRAP: f32 = 15.0;
/// How far each plank is to its side of the lane, the left one first.
const ASIDE: [f32; 2] = [-4.6, 4.6];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClogRaceTuning {
    pub slow: f32,
    pub fast: f32,
    pub window: f32,
    pub stride: f32,
    pub quicken: f32,
    pub slacken: f32,
    pub slip: f32,
    pub trip: f32,
    pub steady: f32,
    pub down: f32,
    pub sure: f32,
    pub unsure: f32,
    pub wrong: f32,
}

/// What everyone is to press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Note {
    Left,
    Right,
    Hop,
}

/// How one player's press came out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Press {
    /// Nothing yet.
    None,
    /// The right button, so many ticks after the beat, or before it.
    On(f32),
    /// The wrong button, or none in time.
    Missed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Team {
    /// Their middle, along the track.
    pub x: f32,
    pub note: Note,
    /// The foot that goes next, once a hop is over.
    pub foot: Note,
    /// The tick of play the beat falls on, and ticks from beat to beat.
    pub at: f32,
    pub period: f32,
    pub beats: u32,
    pub pressed: Vec<Press>,
    /// The last beat's, and the tick it came down, for what is said of it.
    pub last: Vec<Press>,
    pub stepped: u32,
    /// At 1 they go over.
    pub wobble: f32,
    /// Ticks until they are up again.
    pub down: u32,
    /// Where the left plank and the right one are, and were a step ago.
    pub planks: [f32; 2],
    pub were: [f32; 2],
    pub hopped: bool,
    /// The next bar, and the ones knocked down.
    pub bar: usize,
    pub knocked: Vec<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClogRace {
    pub party: Party,
    pub teams: Vec<Team>,
    pub eye: f32,
}

impl Team {
    fn new(tuning: &ClogRaceTuning) -> Team {
        let period = tuning.slow * HZ as f32;
        Team {
            x: 0.0,
            note: Note::Left,
            foot: Note::Left,
            at: period * 1.5,
            period,
            beats: 0,
            pressed: vec![Press::None; MATES],
            last: vec![Press::None; MATES],
            stepped: 0,
            wobble: 0.0,
            down: 0,
            planks: [0.0; 2],
            were: [0.0; 2],
            hopped: false,
            bar: 0,
            knocked: vec![false; BARS.len()],
        }
    }

    fn window(&self, tuning: &ClogRaceTuning) -> f32 {
        self.period * tuning.window
    }

    /// What comes at `x`, when `foot` is next and `bar` the next bar.
    fn note_at(tuning: &ClogRaceTuning, x: f32, foot: Note, bar: usize) -> Note {
        let near = BARS
            .get(bar)
            .is_some_and(|bar| bar - x < tuning.stride * 1.6);
        if near { Note::Hop } else { foot }
    }

    /// This beat's note and those after it, if nobody slips.
    pub fn ahead(&self, tuning: &ClogRaceTuning, many: usize) -> Vec<Note> {
        let (mut x, mut foot, mut bar) = (self.x, self.foot, self.bar);
        let mut notes = Vec::new();
        for at in 0..many {
            let note = if at == 0 {
                self.note
            } else {
                Team::note_at(tuning, x, foot, bar)
            };
            notes.push(note);
            x += tuning.stride;
            if note == Note::Hop {
                bar += 1;
                x = x.max(BARS.get(bar - 1).map_or(x, |bar| bar + 6.0));
            } else {
                foot = other(foot);
            }
        }
        notes
    }

    /// The beat comes down: how far they get, and whether they stay up.
    fn comes_down(&mut self, tuning: &ClogRaceTuning, tick: u32, now: f32) -> bool {
        let window = self.window(tuning);
        let mut missed = 0;
        let mut off = 0.0;
        for press in &self.pressed {
            match press {
                Press::On(by) => off += by.abs() / window,
                _ => missed += 1,
            }
        }
        let good = MATES - missed;
        let tight = 1.0 - off / good.max(1) as f32;
        let went = tuning.stride * good as f32 / MATES as f32 * (0.75 + 0.35 * tight);
        self.were = self.planks;
        self.x += went;
        self.hopped = self.note == Note::Hop;
        if self.hopped {
            let bar = BARS[self.bar];
            self.x = self.x.max(bar + 6.0);
            self.knocked[self.bar] = missed > 0;
            self.bar += 1;
            self.planks = [self.x; 2];
        } else {
            let (lead, trail) = if self.note == Note::Left {
                (0, 1)
            } else {
                (1, 0)
            };
            self.planks[lead] = self.x + 7.0;
            self.planks[trail] = self.planks[trail].max(self.x - 7.0);
            self.foot = other(self.foot);
        }
        if missed == 0 {
            self.wobble = (self.wobble - tuning.steady).max(0.0);
            self.period -= self.period * tuning.quicken * tight.max(0.0);
        } else {
            // A bar that is not hopped by all trips them worse than a slip.
            let worse = if self.hopped { tuning.trip } else { 1.0 };
            self.wobble += tuning.slip * worse * missed as f32;
            self.period += self.period * tuning.slacken * missed as f32;
        }
        let (fast, slow) = (tuning.fast * HZ as f32, tuning.slow * HZ as f32);
        self.period = self.period.clamp(fast, slow);
        self.last = std::mem::replace(&mut self.pressed, vec![Press::None; MATES]);
        self.stepped = tick;
        self.beats += 1;
        self.at += self.period;
        let falls = self.wobble >= 1.0;
        if falls {
            self.down = steps(tuning.down);
            self.wobble = 0.0;
            self.period = slow;
            self.at = now + self.down as f32 + self.period;
            self.planks = [self.x; 2];
        }
        self.note = Team::note_at(tuning, self.x, self.foot, self.bar);
        falls
    }
}

fn other(foot: Note) -> Note {
    if foot == Note::Left {
        Note::Right
    } else {
        Note::Left
    }
}

/// The note a player pressed, if they pressed one.
fn played(pressed: &Keys) -> Option<Note> {
    match pressed {
        Keys { a: true, .. } => Some(Note::Hop),
        Keys { left: true, .. } => Some(Note::Left),
        Keys { right: true, .. } => Some(Note::Right),
        _ => None,
    }
}

impl ClogRace {
    pub fn new(seed: u64, tuning: &Tuning) -> ClogRace {
        let mut round = ClogRace {
            party: Party::new(seed),
            teams: Vec::new(),
            eye: 0.0,
        };
        crate::party::next_go(&mut round, tuning);
        round
    }

    pub fn camera(&self) -> Camera3 {
        Camera3::look(
            vec3(self.eye + 26.0, 176.0, 112.0),
            vec3(self.eye + 44.0, 6.0, 8.0),
        )
    }

    /// The middle of a team's lane.
    fn lane(team: usize) -> f32 {
        if team == 0 { 26.0 } else { -40.0 }
    }
}

impl Play for ClogRace {
    fn party(&self) -> &Party {
        &self.party
    }

    fn party_mut(&mut self) -> &mut Party {
        &mut self.party
    }

    fn begin(&mut self, tuning: &Tuning) {
        self.teams = vec![Team::new(&tuning.clog_race); 2];
        self.eye = 0.0;
    }

    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys {
        let rules = &tuning.clog_race;
        let mine = &self.teams[team(seat)];
        let beat = mine.beats as f32 + 1.0;
        let (note, at, period) = (mine.note, mine.at, mine.period);
        if self.party.minds[seat].mark.x != beat {
            // How far off this press will be, and whether it is the wrong foot.
            let off = self.party.between(seat, rules.sure, rules.unsure);
            let wrong = self.party.between(seat, 0.2, 1.8) * rules.wrong;
            let rng = &mut self.party.rng;
            let off = (rng.range_f32(-off, off) + rng.range_f32(-off, off)) * period;
            let slips = rng.chance(if note == Note::Hop {
                wrong * 3.0
            } else {
                wrong
            });
            self.party.minds[seat].mark = vec2(beat, off);
            self.party.minds[seat].mood = if slips { 1.0 } else { 0.0 };
        }
        let now = self.party.phase_tick as f32;
        let mind = &self.party.minds[seat];
        let due = at + mind.mark.y;
        let mut keys = Keys::default();
        if mine.down == 0 && now >= due && now < due + 5.0 {
            let note = match note {
                foot if mind.mood == 0.0 => foot,
                Note::Hop => Note::Left,
                foot => other(foot),
            };
            keys.left = note == Note::Left;
            keys.right = note == Note::Right;
            keys.a = note == Note::Hop;
        }
        keys
    }

    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>) {
        let rules = &tuning.clog_race;
        if self.party.playing() {
            let now = self.party.phase_tick as f32;
            for side in 0..2 {
                let mine = &mut self.teams[side];
                if mine.down > 0 {
                    mine.down -= 1;
                    continue;
                }
                let window = mine.window(rules);
                for (place, seat) in mates(side).enumerate() {
                    let off = now - mine.at;
                    if let Some(note) = played(&self.party.pressed[seat])
                        && mine.pressed[place] == Press::None
                        && off.abs() <= window
                    {
                        mine.pressed[place] = if note == mine.note {
                            Press::On(off)
                        } else {
                            Press::Missed
                        };
                    }
                }
                let all = mine.pressed.iter().all(|press| *press != Press::None);
                if now > mine.at + window || all && now >= mine.at {
                    let bar = mine.bar;
                    let falls = mine.comes_down(rules, self.party.tick, now);
                    events.push(Event::Stepped { team: side });
                    if mine.bar > bar && mine.knocked[bar] {
                        events.push(Event::Struck { seat: side });
                    }
                    if falls {
                        events.push(Event::Stumbled { seat: side });
                    }
                }
            }
            let home: Vec<usize> = (0..2).filter(|&side| self.teams[side].x >= LONG).collect();
            if !home.is_empty() {
                // Both on one step: the farther, or both.
                let far = home
                    .iter()
                    .map(|&side| self.teams[side].x)
                    .fold(0.0, f32::max);
                let won = (0..SEATS)
                    .filter(|&seat| self.teams[team(seat)].x == far)
                    .collect();
                self.party.win(won, events);
            }
        }
        let mine = self.teams[0].x;
        let ahead = self.teams[1].x - mine;
        // A little toward the others, so that they are in view when close.
        let to = mine + ahead.clamp(-60.0, 90.0) * 0.4;
        self.eye += (to - self.eye) * 0.06;
    }

    fn stance(&self, _tuning: &Tuning, seat: usize) -> Stance {
        self.stand(seat)
    }

    fn is_in(&self, _seat: usize) -> bool {
        true
    }

    fn check(&self) -> Result<(), String> {
        for (side, mine) in self.teams.iter().enumerate() {
            if !(0.0..LONG + 100.0).contains(&mine.x) || !(0.0..1.0).contains(&mine.wobble) {
                return Err(format!("team {side} is off: {mine:?}"));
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
            .haze(HORIZON.with_alpha(130), 420.0, 1100.0)
            .sky(SKY, HORIZON);
        self.draw_street(d);
        for side in 0..2 {
            self.draw_team(side, d);
        }
        if self.party.phase == Phase::Over {
            let at = vec3(self.eye + 60.0, 0.0, 30.0);
            fx::confetti(d, self.party.phase_tick, at, 130.0);
        }
        d.end_scene();
        self.draw_notes(tuning, d);
        let (mine, theirs) = (&self.teams[0], &self.teams[1]);
        let ahead = ((mine.x - theirs.x) / 16.0).round() as i32;
        let line = match ahead {
            0 => "NECK AND NECK".to_string(),
            1.. => format!("{ahead} M AHEAD"),
            _ => format!("{} M BEHIND", -ahead),
        };
        let left = ((LONG - mine.x).max(0.0) / 16.0) as u32;
        let words = Words {
            go: "LEFT!",
            how: "STEP WITH YOUR TEAM, ON THE BEAT",
            keys: "LEFT, RIGHT, LEFT   {a}: HOP THE BARS",
            line: Some(format!("{line}   {left} M TO GO")),
            won: Some(match self.party.winners.contains(&0) {
                true => "YOUR TEAM WINS!".to_string(),
                false => "THEY WIN".to_string(),
            }),
            you: Some(self.stand(0).feet + vec3(0.0, 0.0, 26.0)),
            out: None,
        };
        hud::draw(self, tuning, camera, &words, d);
    }
}

const SKY: Color = Color::hex(0x55a8e8);
const HORIZON: Color = Color::hex(0xe6f0e6);
const LEFT: Color = Color::hex(0x3f8fe0);
const RIGHT: Color = Color::hex(0xe2533d);
const HOP: Color = Color::hex(0xf2c230);

impl ClogRace {
    fn draw_street(&self, d: &mut DrawList) {
        let near = |x: f32, wide: f32| (x - self.eye - 40.0).abs() < 330.0 + wide;
        let tick = self.party.tick as f32;
        for part in -4..13i32 {
            let x = part as f32 * 160.0;
            if near(x + 80.0, 180.0) {
                for (id, name) in STREET.into_iter().enumerate() {
                    d.solid(name, vec3(x, 0.0, 0.0))
                        .no_shadow()
                        .tag("road", id as u32);
                }
            }
        }
        for side in 0..2 {
            let y = Self::lane(side);
            for (at, &bar) in BARS.iter().enumerate() {
                if !near(bar, 20.0) {
                    continue;
                }
                let id = (side * 10 + at) as u32;
                if self.teams[side].knocked[at] {
                    d.solid("hurdle_down", vec3(bar + 14.0, y, 0.0))
                        .turn(0.3)
                        .tag("bar", id);
                } else {
                    d.solid("hurdle", vec3(bar, y, 0.0)).tag("bar", id);
                }
            }
        }
        // The line at the end, in squares, under the arch.
        if near(LONG + 28.0, 60.0) {
            for square in 0..22 {
                let (row, spot) = (square / 11, square % 11);
                let color = if (row + spot) % 2 == 0 { INK } else { INK_DARK };
                let (x, y) = (LONG + 24.0 + row as f32 * 7.0, -68.0 + spot as f32 * 12.0);
                d.block(vec3(x, y, 0.0), vec3(7.0, 12.0, 1.0), color)
                    .no_shadow()
                    .tag("finish", 0);
            }
            for name in GATE {
                d.solid(name, vec3(LONG + 44.0, 0.0, 0.0)).tag("finish", 1);
            }
        }
        // Down the street: bamboo poles with flags between, tall banners,
        // palms, houses and carts, everyone who lives there, and their hens.
        for post in -3..19i32 {
            let x = post as f32 * 90.0;
            if !near(x + 45.0, 130.0) {
                continue;
            }
            let id = (post + 3) as u32;
            d.solid("post", vec3(x, -100.0, 0.0))
                .no_shadow()
                .tag("post", id);
            let sway = trig::sin(tick * 0.05 + x) * 0.05;
            d.solid("merah", vec3(x, -100.0, 64.0))
                .orient(Turn3::about(vec3(1.0, 0.0, 0.0), sway))
                .no_shadow()
                .tag("flag", id);
            let mut stands = |name: &'static str, x: f32, y: f32, turn: f32, scale: f32| {
                d.solid(name, vec3(x, y, 0.0))
                    .turn(turn)
                    .scale(scale)
                    .no_shadow()
                    .tag("behind", id);
            };
            let own = fx::chance(id);
            let flap = trig::sin(tick * 0.06 + own * 9.0) * 0.18;
            stands(
                ["banner_0", "banner_1", "banner_2"][id as usize % 3],
                x + 22.0,
                -112.0,
                flap,
                0.92,
            );
            stands(
                "palm",
                x + 74.0,
                -186.0 - own * 60.0,
                own * 6.0,
                1.15 + own * 0.3,
            );
            match id % 3 {
                0 => HOUSE_A
                    .map(|name| stands(name, x + 44.0, -182.0, 0.0, 1.0))
                    .len(),
                1 => HOUSE_B
                    .map(|name| stands(name, x + 44.0, -186.0, 0.0, 1.0))
                    .len(),
                _ => {
                    stands("stall", x + 30.0, -124.0, 0.0, 1.05);
                    stands("banana", x + 58.0, -176.0, own * 6.0, 1.5);
                    stands("banana", x + 16.0, -196.0, own * 3.0, 1.2);
                    0
                }
            };
            for bush in 0..3u32 {
                let y = 88.0 + fx::chance(id * 3 + bush) * 34.0;
                let x = x + bush as f32 * 30.0;
                stands(
                    if bush == 1 { "tuft_a" } else { "hibiscus" },
                    x,
                    y,
                    own * 5.0,
                    1.0,
                );
            }
            if id % 4 == 1 {
                let walk = trig::sin(tick * 0.008 + own * 6.0);
                stands(
                    "hen",
                    x + walk * 30.0,
                    94.0 + own * 14.0,
                    if trig::cos(tick * 0.008 + own * 6.0) > 0.0 {
                        0.0
                    } else {
                        3.1
                    },
                    1.0,
                );
            }
        }
        let fans = (0..64u32)
            .map(|one| {
                let x = -60.0 + one as f32 * 22.0 + fx::chance(one) * 9.0;
                (vec3(x, -104.0 - (one % 3) as f32 * 7.0, 0.0), 1.57)
            })
            .filter(|(at, _)| near(at.x, 60.0));
        fx::crowd(d, self.party.tick, self.party.phase == Phase::Over, fans);
    }

    /// How far a step has come, from 0 to 1.
    fn stepping(&self, side: usize) -> f32 {
        let mine = &self.teams[side];
        if mine.beats == 0 {
            return 1.0;
        }
        let since = self.party.tick.saturating_sub(mine.stepped) as f32;
        (since / (mine.period * 0.45)).min(1.0)
    }

    /// The turn a team has by its wobble, or on its way over and up again.
    fn tilt(&self, side: usize) -> f32 {
        let mine = &self.teams[side];
        if mine.down > 0 {
            let whole = self.party.tick.saturating_sub(mine.stepped) as f32 * DT;
            let left = mine.down as f32 * DT;
            return 1.42 * (whole * 3.2).min(1.0) * (left * 2.6).min(1.0);
        }
        trig::sin(self.party.tick as f32 * 0.22) * mine.wobble * 0.34
    }

    /// Where a player stands: their feet in the straps.
    fn stand(&self, seat: usize) -> Stance {
        let side = team(seat);
        let mine = &self.teams[side];
        let done = self.stepping(side);
        let plank = |foot: usize| mine.were[foot] + (mine.planks[foot] - mine.were[foot]) * done;
        // Up with the planks, half way with one.
        let lifts = self.lifts(side);
        let up = (lifts[0] + lifts[1]) * 0.5;
        let middle = (plank(0) + plank(1)) * 0.5;
        let place = (seat / 2) as f32;
        let tilt = Turn3::about(vec3(1.0, 0.0, 0.0), -self.tilt(side));
        let at = vec3(middle + (1.5 - place) * STRAP, Self::lane(side), 3.0 + up);
        let mut stance = Stance::new(seat, at, 0.0);
        stance.tilt = tilt;
        stance.beat = self.party.tick;
        stance.shirt = Some([figure::RED, figure::BLUE][side]);
        let won = self.party.phase == Phase::Over && self.party.winners.contains(&seat);
        stance.arms = if mine.down > 0 || won {
            Arms::Up
        } else if place == 0.0 {
            Arms::Out
        } else {
            Arms::Ahead
        };
        // Each boot stays in its strap, wherever the plank is.
        let soles = [0, 1].map(|foot| {
            let x = plank(foot) + (1.5 - place) * STRAP;
            vec3(x, Self::lane(side) + ASIDE[foot], 3.0 + lifts[foot])
        });
        stance.doing = Doing::Strapped { soles };
        stance
    }

    /// How high each plank of a team is lifted now.
    fn lifts(&self, side: usize) -> [f32; 2] {
        let mine = &self.teams[side];
        let lift = trig::sin(self.stepping(side) * std::f32::consts::PI);
        [0, 1].map(|foot| {
            let moved = (mine.planks[foot] - mine.were[foot]).abs() > 1.0;
            match (mine.hopped, moved) {
                (true, _) => lift * 15.0,
                (false, true) => lift * 5.0,
                _ => 0.0,
            }
        })
    }

    fn draw_team(&self, side: usize, d: &mut DrawList) {
        let mine = &self.teams[side];
        let done = self.stepping(side);
        let lifts = self.lifts(side);
        for foot in 0..2 {
            let x = mine.were[foot] + (mine.planks[foot] - mine.were[foot]) * done;
            let moved = (mine.planks[foot] - mine.were[foot]).abs() > 1.0;
            let up = lifts[foot];
            let y = Self::lane(side) + ASIDE[foot];
            let tag = ("clog", (side * 2 + foot) as u32);
            d.solid(["clog_0", "clog_1"][side], vec3(x, y, up))
                .tag(tag.0, tag.1);
            // Both feet of four come down on the street at once.
            if moved && done > 0.98 && self.party.playing() {
                let since = self.party.tick.saturating_sub(mine.stepped);
                let landed = (mine.period * 0.45) as u32;
                for end in [-1.0f32, 1.0] {
                    fx::dust(
                        d,
                        vec3(x + end * 30.0, y, 0.5),
                        since.saturating_sub(landed),
                        (side * 4 + foot * 2) as u32 + u32::from(end > 0.0),
                        "dust",
                    );
                }
            }
        }
        for seat in mates(side) {
            let stance = self.stand(seat);
            if seat == 0 {
                ring(d, vec3(stance.feet.x, stance.feet.y, 0.3));
            }
            let toy = self.party.bodies[seat].draw(d, &stance);
            if mine.down > 0 {
                fx::stars(d, toy.over(), self.party.tick, seat as u32);
            }
        }
    }

    /// A foot to each side, which lights up as you step with it: where a thumb
    /// taps on a phone.
    fn draw_feet(&self, d: &mut DrawList) {
        let held = self.party.keys[0];
        for (id, (x, color, name, down)) in [
            (66.0, LEFT, "<", held.left),
            (574.0, RIGHT, ">", held.right),
        ]
        .into_iter()
        .enumerate()
        {
            let at = vec2(x, 262.0);
            let (radius, alpha) = if down { (42.0, 235) } else { (38.0, 130) };
            d.circle(at, radius, color.with_alpha(alpha))
                .tag("foot", id as u32);
            written(d, at - vec2(15.0, 14.0), name, 4, INK, ("foot", id as u32));
        }
    }

    /// The beats on their way to the mark, in the middle at the bottom.
    fn draw_notes(&self, tuning: &Tuning, d: &mut DrawList) {
        if self.party.phase == Phase::Over {
            return;
        }
        let mine = &self.teams[0];
        self.draw_feet(d);
        let (mark, y) = (vec2(240.0, 282.0), 282.0);
        d.round_rect(Rect::new(150.0, y - 24.0, 340.0, 48.0), 8.0, PANEL)
            .tag("notes", 0);
        d.circle(mark, 20.0, INK_DARK).tag("notes", 1);
        d.circle(mark, 18.0, Color::hex(0x5a6684)).tag("notes", 1);
        let now = if self.party.playing() {
            self.party.phase_tick as f32
        } else {
            // They stand and wait where the first beats will come from.
            0.0
        };
        if mine.down > 0 {
            written(
                d,
                vec2(272.0, y - 7.0),
                "OVER YOU GO!",
                2,
                INK,
                ("notes", 2),
            );
            return;
        }
        for (at, note) in mine.ahead(&tuning.clog_race, 5).into_iter().enumerate() {
            let off = (mine.at + at as f32 * mine.period - now) / mine.period;
            let x = mark.x + off * 62.0;
            if !(168.0..470.0).contains(&x) {
                continue;
            }
            let (color, name) = match note {
                Note::Left => (LEFT, "<"),
                Note::Right => (RIGHT, ">"),
                Note::Hop => (HOP, "{a}"),
            };
            d.circle(vec2(x, y), 15.0, color).tag("note", at as u32);
            written(d, vec2(x - 7.0, y - 7.0), name, 2, INK, ("note", at as u32));
        }
        // What your own last press was.
        if mine.beats > 0 && self.party.tick < mine.stepped + steps(0.45) {
            let window = mine.window(&tuning.clog_race);
            let (word, color) = match mine.last[0] {
                Press::On(off) if off.abs() < window * 0.4 => ("TIGHT!", HOP),
                Press::On(off) if off < 0.0 => ("EARLY", INK),
                Press::On(_) => ("LATE", INK),
                _ => ("MISSED", RIGHT),
            };
            let x = mark.x - word.len() as f32 * 8.0;
            written(d, vec2(x, y - 46.0), word, 2, color, ("said", 0));
        }
    }
}
