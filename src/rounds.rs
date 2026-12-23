//! The rounds there are: what each is called, the game it comes from, and the
//! one type that is any of them. A new round is a module, a name here and a
//! table in `tuning.toml`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::barrel::Barrel;
use crate::bo_taoshi::BoTaoshi;
use crate::burning_ball::BurningBall;
use crate::canal_poles::CanalPoles;
use crate::clog_race::ClogRace;
use crate::haka_pei::HakaPei;
use crate::logrolling::{self, Logrolling};
use crate::mamba::Mamba;
use crate::party::{self, Play};
use crate::{Event, Tuning, look};

/// What the pick screen says of a round.
#[derive(Debug, PartialEq)]
pub struct Card {
    /// What `start` in `tuning.toml` calls it.
    pub id: &'static str,
    pub title: &'static str,
    /// The real game's name, and whose it is.
    pub from: &'static str,
    /// How the round is won.
    pub how: &'static str,
    /// One true thing about the real game.
    pub truth: &'static str,
    pub buttons: &'static str,
}

pub const CARDS: [Card; 8] = [
    Card {
        id: "logrolling",
        title: "LOGROLLING",
        from: "THE LOG DRIVES OF THE UNITED STATES AND CANADA",
        how: "EIGHT ON ONE LOG, AND THE RIVER TURNS IT. THE LAST ONE DRY WINS.",
        truth: "RIVER CREWS WALKED FLOATING TIMBER FOR WORK IN THE 1800S, THEN BEGAN TO RACE EACH OTHER ON IT.",
        buttons: "ARROWS RUN ON THE LOG",
    },
    Card {
        id: "haka_pei",
        title: "HAKA PEI",
        from: "HAKA PEI, OF THE RAPA NUI PEOPLE OF EASTER ISLAND",
        how: "DOWN A VOLCANO ON TWO BANANA TRUNKS, WITH NO BRAKES. SHAKE TOO MUCH AND YOU ARE OFF. THE FARTHEST WINS.",
        truth: "THE REAL RUN IS ABOUT 300 METERS, AND IS OVER IN SOME TEN SECONDS.",
        buttons: "LEFT AND RIGHT LEAN, {a} HOPS",
    },
    Card {
        id: "canal_poles",
        title: "CANAL POLES",
        from: "FIERLJEPPEN, OF FRIESLAND IN THE NETHERLANDS",
        how: "A RACE OVER A CANAL FULL OF POLES. YOUR WEIGHT TIPS THE ONE YOU ARE ON: CLIMB, AND LEAP TO THE NEXT BEFORE IT DROPS YOU IN.",
        truth: "REAL POLES ARE 8 TO 13 METERS TALL, WITH A FLAT PLATE ON THE FOOT SO THEY DO NOT SINK IN THE MUD.",
        buttons: "ARROWS LEAN AND AIM, {a} LEAPS",
    },
    Card {
        id: "mamba",
        title: "MAMBA",
        from: "A PLAYGROUND GAME OF SOUTH AFRICA",
        how: "ONE IS THE SNAKE. WHOEVER IT CATCHES HOLDS ON BEHIND, AND NOBODY MAY PASS THROUGH THE BODY. THE LAST ONE FREE WINS IF THEY STAY SO.",
        truth: "IN THE YARD, THE LAST ONE FREE BECOMES THE NEXT MAMBA. HERE TOO.",
        buttons: "ARROWS RUN, {a} DASHES",
    },
    Card {
        id: "clog_race",
        title: "CLOG RACE",
        from: "BAKIAK, OF INDONESIA, AND BOARD-SHOE RACING, OF THE ZHUANG PEOPLE OF CHINA",
        how: "FOUR TO A TEAM, ALL IN ONE PAIR OF GIANT CLOGS. STEP TOGETHER ON THE BEAT, OR ALL GO OVER LIKE A PLANK.",
        truth: "A REAL PAIR FOR FIVE WEIGHS 8 KILOS, AND A RACE IS 50 METERS OUT AND 50 BACK.",
        buttons: "LEFT, RIGHT, LEFT, AND {a} HOPS",
    },
    Card {
        id: "bo_taoshi",
        title: "BO-TAOSHI",
        from: "BO-TAOSHI, 'BRING DOWN THE POLE', OF JAPAN",
        how: "TWO TEAMS, TWO POLES. JUMP ONTO THEIRS AND HANG ON IT UNTIL IT GOES OVER. KEEP YOURS UP. SHOVES AND KICKS ARE FAIR.",
        truth: "AT THE NATIONAL DEFENSE ACADEMY A TEAM IS 150 STRONG, AND THE ONE WHO SITS ON TOP AND KICKS IS CALLED THE NINJA.",
        buttons: "{a} JUMPS AND GRABS, {b} SHOVES AND KICKS",
    },
    Card {
        id: "burning_ball",
        title: "BURNING BALL",
        from: "UARHUKUA CH'ANAKUA, OF THE PUREPECHA PEOPLE OF MICHOACAN, MEXICO",
        how: "TWO TEAMS WITH STICKS, AT NIGHT, AND THE ONLY LIGHT IS THE BALL. WHERE IT LIES IT BURNS THE FLOOR AWAY. ONE GOAL WINS.",
        truth: "A MATCH OPENS WITH TWO PLAYERS TAPPING THEIR STICKS TOGETHER THREE TIMES. IT IS PLAYED BY DAY TOO, WITH NO FIRE.",
        buttons: "ARROWS RUN, {a} STRIKES",
    },
    Card {
        id: "barrel",
        title: "THE BARREL",
        from: "FASTELAVN, THE CARNIVAL OF DENMARK",
        how: "EIGHT ON THE LID OF ONE HANGING BARREL, WITH A CLUB EACH. KNOCK OUT THE PLANKS UNDER THE OTHERS. THE LAST ONE ON IT WINS.",
        truth: "IN DENMARK THE BARREL IS FULL OF SWEETS. WHO KNOCKS OUT THE BOTTOM IS QUEEN OF CATS, AND WHO BRINGS DOWN THE LAST OF IT IS KING.",
        buttons: "{a} SWINGS THE CLUB, {b} HOPS",
    },
];

/// The round a card is for, being played.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Round {
    Logrolling(Box<Logrolling>),
    HakaPei(Box<HakaPei>),
    CanalPoles(Box<CanalPoles>),
    Mamba(Box<Mamba>),
    ClogRace(Box<ClogRace>),
    BoTaoshi(Box<BoTaoshi>),
    BurningBall(Box<BurningBall>),
    Barrel(Box<Barrel>),
}

impl Round {
    /// The round of `CARDS[card]`.
    pub fn new(card: usize, seed: u64, tuning: &Tuning) -> Round {
        match card {
            0 => Round::Logrolling(Box::new(Logrolling::new(seed, tuning))),
            1 => Round::HakaPei(Box::new(HakaPei::new(seed, tuning))),
            2 => Round::CanalPoles(Box::new(CanalPoles::new(seed, tuning))),
            3 => Round::Mamba(Box::new(Mamba::new(seed, tuning))),
            4 => Round::ClogRace(Box::new(ClogRace::new(seed, tuning))),
            5 => Round::BoTaoshi(Box::new(BoTaoshi::new(seed, tuning))),
            6 => Round::BurningBall(Box::new(BurningBall::new(seed, tuning))),
            _ => Round::Barrel(Box::new(Barrel::new(seed, tuning))),
        }
    }

    /// Logrolling runs by itself: it is older than what the others share.
    pub fn play(&self) -> Option<&dyn Play> {
        Some(match self {
            Round::Logrolling(_) => return None,
            Round::HakaPei(round) => &**round,
            Round::CanalPoles(round) => &**round,
            Round::Mamba(round) => &**round,
            Round::ClogRace(round) => &**round,
            Round::BoTaoshi(round) => &**round,
            Round::BurningBall(round) => &**round,
            Round::Barrel(round) => &**round,
        })
    }

    pub fn play_mut(&mut self) -> Option<&mut dyn Play> {
        Some(match self {
            Round::Logrolling(_) => return None,
            Round::HakaPei(round) => &mut **round,
            Round::CanalPoles(round) => &mut **round,
            Round::Mamba(round) => &mut **round,
            Round::ClogRace(round) => &mut **round,
            Round::BoTaoshi(round) => &mut **round,
            Round::BurningBall(round) => &mut **round,
            Round::Barrel(round) => &mut **round,
        })
    }

    pub fn step(&mut self, tuning: &Tuning, inputs: &[Input], events: &mut Vec<Event>) {
        if let Round::Logrolling(round) = self {
            let mut said = Vec::new();
            round.step(tuning, inputs, &mut said);
            events.extend(said.into_iter().map(Event::Log));
        } else if let Some(round) = self.play_mut() {
            let mut said = Vec::new();
            party::step(round, tuning, inputs, &mut said);
            events.extend(said.into_iter().map(Event::Party));
        }
    }

    pub fn draw(&self, tuning: &Tuning, d: &mut DrawList) {
        match self {
            Round::Logrolling(round) => look::draw(round, tuning, d),
            _ => {
                if let Some(round) = self.play() {
                    round.draw(tuning, d);
                }
            }
        }
    }

    pub fn check(&self) -> Result<(), String> {
        match self {
            Round::Logrolling(round) => round.check(),
            _ => self.play().map_or(Ok(()), party::check),
        }
    }

    /// Goes won by seat, the seats that won the last one while it is over, and
    /// whether `seat` is still in this one.
    pub fn wins(&self) -> &[u32] {
        match self {
            Round::Logrolling(round) => &round.wins,
            _ => self.play().map_or(&[], |round| &round.party().wins),
        }
    }

    pub fn is_in(&self, seat: usize) -> bool {
        match self {
            Round::Logrolling(round) => round.rollers[seat].is_dry(),
            _ => self.play().is_some_and(|round| round.is_in(seat)),
        }
    }

    pub fn over(&self) -> bool {
        match self {
            Round::Logrolling(round) => round.phase == logrolling::Phase::Over,
            _ => (self.play()).is_some_and(|round| round.party().phase == party::Phase::Over),
        }
    }
}
