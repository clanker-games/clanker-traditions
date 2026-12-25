//! What every round but logrolling shares: the drum before it starts, who is
//! playing, the buttons people and bots hold, who won, and the wait before the
//! next go. A round is a type that implements `Play`; `step` runs any of them.
//!
//! People and bots press the same buttons, `Keys`: a round never knows which
//! of the two a seat is.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::figure::{Body, Stance};
use crate::{SEATS, Tuning, steps};

/// A fact a round emits during a step. The rounds share one list, since they
/// share their sounds.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The drum before a go, `left` beats to come after it.
    Beat {
        left: u32,
    },
    Go,
    Jumped {
        seat: usize,
    },
    /// Two players ran into each other hard.
    Bumped {
        seat: usize,
        other: usize,
    },
    /// Wood on wood, or on the ball.
    Struck {
        seat: usize,
    },
    /// A player took hold of something: a pole, or another's back.
    Caught {
        seat: usize,
    },
    /// Down but not out.
    Stumbled {
        seat: usize,
    },
    /// Both planks of a team's clogs came down, together.
    Stepped {
        team: usize,
    },
    /// Something large gave way.
    Cracked,
    Splashed {
        seat: usize,
    },
    /// Out for the rest of this go.
    Out {
        seat: usize,
        place: u32,
    },
    /// Over the line.
    Finished {
        seat: usize,
        place: u32,
    },
    Won {
        seats: Vec<usize>,
    },
}

/// The sound of an event, a name in `assets/sounds.toml`.
pub fn sound(event: &Event) -> Option<&'static str> {
    Some(match event {
        Event::Beat { .. } => "drum",
        Event::Go => "go",
        Event::Jumped { .. } => "hop",
        Event::Bumped { .. } => "bump",
        Event::Struck { .. } => "strike",
        Event::Caught { .. } => "grab",
        Event::Stumbled { .. } => "tumble",
        Event::Stepped { .. } => "clogs",
        Event::Cracked => "crack",
        Event::Splashed { .. } => "splash",
        Event::Out { .. } => "tumble",
        Event::Finished { .. } => "finish",
        Event::Won { .. } => "win",
    })
}

/// The buttons a seat holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Keys {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub a: bool,
    pub b: bool,
}

impl Keys {
    pub fn of(input: &Input) -> Keys {
        Keys {
            left: input.left,
            right: input.right,
            up: input.up,
            down: input.down,
            a: input.a,
            b: input.b,
        }
    }

    pub fn x(&self) -> f32 {
        f32::from(i8::from(self.right) - i8::from(self.left))
    }

    pub fn y(&self) -> f32 {
        f32::from(i8::from(self.down) - i8::from(self.up))
    }

    /// The way held, of length 1, or none.
    pub fn way(&self) -> Vec2 {
        vec2(self.x(), self.y()).normalized()
    }

    /// The arrows nearest to `way`, one of eight ways, or none for a short one.
    pub fn toward(way: Vec2) -> Keys {
        let way = if way.length() < 0.3 {
            Vec2::ZERO
        } else {
            way.normalized()
        };
        Keys {
            left: way.x < -0.38,
            right: way.x > 0.38,
            up: way.y < -0.38,
            down: way.y > 0.38,
            ..Keys::default()
        }
    }

    /// Those held now that were not held in `prev`.
    fn newly(&self, prev: &Keys) -> Keys {
        Keys {
            left: self.left && !prev.left,
            right: self.right && !prev.right,
            up: self.up && !prev.up,
            down: self.down && !prev.down,
            a: self.a && !prev.a,
            b: self.b && !prev.b,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// The drum: everyone stands and nobody moves.
    Ready,
    Playing,
    Over,
}

/// A bot's own part: how good it is, and what it is up to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mind {
    /// From 0 to 1, drawn when the game begins, and kept.
    pub skill: f32,
    /// The tick it next looks at the game and makes up its mind.
    pub next: u32,
    /// Two places for whatever a round has a bot remember.
    pub mood: f32,
    pub mark: Vec2,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Party {
    pub rng: Rng,
    pub phase: Phase,
    /// Ticks since this go's drum began, and since the phase did.
    pub tick: u32,
    pub phase_tick: u32,
    /// Which go this is, from 1.
    pub go: u32,
    pub minds: Vec<Mind>,
    pub keys: Vec<Keys>,
    pub pressed: Vec<Keys>,
    /// Which seats a person plays.
    pub person: Vec<bool>,
    /// Goes won, by seat, and who won the last one.
    pub wins: Vec<u32>,
    pub winners: Vec<usize>,
    /// How many are out, for the places.
    pub outs: u32,
    pub finished: u32,
    /// Ticks for which the go has gone on with no person left in it.
    pub waited: u32,
    /// How each player is seen, by seat. No rule reads it.
    pub bodies: Vec<Body>,
}

impl Party {
    pub fn new(seed: u64) -> Party {
        let mut rng = Rng::new(seed);
        let minds = (0..SEATS)
            .map(|_| Mind {
                skill: rng.f32(),
                next: 0,
                mood: 0.0,
                mark: Vec2::ZERO,
            })
            .collect();
        Party {
            rng,
            phase: Phase::Ready,
            tick: 0,
            phase_tick: 0,
            go: 0,
            minds,
            keys: vec![Keys::default(); SEATS],
            pressed: vec![Keys::default(); SEATS],
            person: vec![false; SEATS],
            wins: vec![0; SEATS],
            winners: Vec::new(),
            outs: 0,
            finished: 0,
            waited: 0,
            bodies: Vec::new(),
        }
    }

    pub fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_tick = 0;
    }

    pub fn playing(&self) -> bool {
        self.phase == Phase::Playing
    }

    /// Whether the go is over and `seats` won it: the first call of a go counts.
    pub fn win(&mut self, seats: Vec<usize>, events: &mut Vec<Event>) {
        if self.phase == Phase::Over {
            return;
        }
        for &seat in &seats {
            self.wins[seat] += 1;
        }
        self.winners = seats.clone();
        events.push(Event::Won { seats });
        self.enter(Phase::Over);
    }

    /// Puts `seat` out, and gives the place it came in.
    pub fn out(&mut self, seat: usize, events: &mut Vec<Event>) -> u32 {
        let place = SEATS as u32 - self.outs;
        self.outs += 1;
        events.push(Event::Out { seat, place });
        place
    }

    /// `seat` is over the line, and gets the next place.
    pub fn finish(&mut self, seat: usize, events: &mut Vec<Event>) -> u32 {
        self.finished += 1;
        let place = self.finished;
        events.push(Event::Finished { seat, place });
        place
    }

    /// A number of the bot's own: `best` for the most skilled of them, `worst`
    /// for the least.
    pub fn between(&self, seat: usize, best: f32, worst: f32) -> f32 {
        best + (worst - best) * (1.0 - self.minds[seat].skill)
    }

    /// Whether the bot looks again now. Between two looks it holds what it
    /// held, `quick` seconds for the best of them and `slow` for the worst.
    pub fn looks(&mut self, seat: usize, quick: f32, slow: f32) -> bool {
        if self.tick < self.minds[seat].next {
            return false;
        }
        let wait = self.between(seat, quick, slow) * self.rng.range_f32(0.7, 1.3);
        self.minds[seat].next = self.tick + steps(wait).max(1);
        true
    }
}

/// A round.
pub trait Play {
    fn party(&self) -> &Party;
    fn party_mut(&mut self) -> &mut Party;
    /// Sets everything up for the next go.
    fn begin(&mut self, tuning: &Tuning);
    /// What the bot in `seat` holds this step.
    fn think(&mut self, tuning: &Tuning, seat: usize) -> Keys;
    /// A step of the round, with everyone's buttons in the party. It runs on
    /// after the go is over, with nothing held, so that what is falling lands.
    fn run(&mut self, tuning: &Tuning, events: &mut Vec<Event>);
    /// How `seat` stands now, for its body, which follows it.
    fn stance(&self, tuning: &Tuning, seat: usize) -> Stance;
    /// Whether `seat` still has something to win.
    fn is_in(&self, seat: usize) -> bool;
    fn draw(&self, tuning: &Tuning, d: &mut DrawList);
    fn check(&self) -> Result<(), String>;
}

/// One step of any round. `inputs` has the seats people play, from 0; a bot
/// plays every other, and any that is away.
pub fn step(round: &mut dyn Play, tuning: &Tuning, inputs: &[Input], events: &mut Vec<Event>) {
    let phase = round.party().phase;
    let beat = steps(tuning.party.beat).max(1);
    if phase == Phase::Ready {
        let party = round.party_mut();
        if party.phase_tick >= beat * tuning.party.beats {
            party.enter(Phase::Playing);
            events.push(Event::Go);
        } else if party.phase_tick.is_multiple_of(beat) {
            let left = tuning.party.beats - 1 - party.phase_tick / beat;
            events.push(Event::Beat { left });
        }
    }
    let playing = round.party().playing();
    let mut again = false;
    let mut waiting = true;
    for seat in 0..SEATS {
        let person = inputs.get(seat).filter(|input| !input.away);
        let keys = match person {
            Some(input) => Keys::of(input),
            None if playing && round.is_in(seat) => round.think(tuning, seat),
            None => Keys::default(),
        };
        let is_in = round.is_in(seat);
        let party = round.party_mut();
        party.person[seat] = person.is_some();
        let pressed = keys.newly(&party.keys[seat]);
        party.keys[seat] = keys;
        party.pressed[seat] = pressed;
        if person.is_some() {
            again |= pressed.a;
            waiting &= !is_in;
        }
    }
    // The next go: when a person asks, once the go is over or no person is left
    // in it, or by itself after a rest. A press that was still for the go does
    // not ask: whoever mashes a button sees how they went out.
    let party = round.party_mut();
    party.waited = if waiting && playing {
        party.waited + 1
    } else {
        0
    };
    let rested = party.phase == Phase::Over && party.phase_tick >= steps(tuning.party.rest);
    let may = match party.phase {
        Phase::Ready => false,
        Phase::Playing => party.waited > steps(0.7),
        Phase::Over => party.phase_tick > steps(0.5),
    };
    if rested || again && may {
        next_go(round, tuning);
        return;
    }
    if !round.party().playing() {
        let party = round.party_mut();
        let held = party.keys.clone();
        party.pressed.fill(Keys::default());
        party.keys.fill(Keys::default());
        round.run(tuning, events);
        // What is held as the drum ends is not a press.
        round.party_mut().keys = held;
    } else {
        round.run(tuning, events);
    }
    let party = round.party_mut();
    party.tick += 1;
    party.phase_tick += 1;
    let mut bodies = std::mem::take(&mut party.bodies);
    for (seat, body) in bodies.iter_mut().enumerate() {
        body.step(&round.stance(tuning, seat));
    }
    round.party_mut().bodies = bodies;
}

/// Everyone back to the start, with their wins kept.
pub fn next_go(round: &mut dyn Play, tuning: &Tuning) {
    let party = round.party_mut();
    party.go += 1;
    party.tick = 0;
    party.outs = 0;
    party.finished = 0;
    party.waited = 0;
    party.enter(Phase::Ready);
    for mind in &mut party.minds {
        mind.next = 0;
        mind.mood = 0.0;
        mind.mark = Vec2::ZERO;
    }
    round.begin(tuning);
    let bodies = (0..SEATS).map(|seat| Body::new(&round.stance(tuning, seat)));
    round.party_mut().bodies = bodies.collect();
}

/// What holds in every round.
pub fn check(round: &dyn Play) -> Result<(), String> {
    let party = round.party();
    let lists = [
        party.minds.len(),
        party.keys.len(),
        party.pressed.len(),
        party.person.len(),
        party.wins.len(),
        party.bodies.len(),
    ];
    if lists != [SEATS; 6] {
        return Err("a list by seat is not as long as the seats".to_string());
    }
    round.check()
}

/// In a round of two teams, the seats of each: yours is 0, and the odd seats
/// are the other.
pub fn team(seat: usize) -> usize {
    seat % 2
}

/// The seats of a team.
pub fn mates(team: usize) -> impl Iterator<Item = usize> {
    (team..SEATS).step_by(2)
}
