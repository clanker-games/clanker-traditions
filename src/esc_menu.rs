//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-31: the rolling log. A row is a side of it, the one chosen turned to
//! the sun, with four of the toys on top and everyone's wins on the bank. The
//! pick screen is another menu, `src/menu.rs`.

use engine::prelude::*;

use crate::look::COLORS;
use crate::menu::Menu;
use crate::rounds::CARDS;
use crate::{CANVAS_SIZE, SEATS, Screen, World};

const DARKEST: Color = Color::hex(0x4a2c32);
const STUB: Color = Color::hex(0x6b4434);
const BARK: Color = Color::hex(0x946240);
/// The two sides behind the title, light enough to read it on.
const OVER: [Color; 2] = [Color::hex(0xa8744c), Color::hex(0xbb8757)];
const WOOD: Color = Color::hex(0xc99a62);
const PALE: Color = Color::hex(0xf2dcae);
const INK: Color = Color::hex(0x2a2338);
const RED: Color = Color::hex(0xdc3c3a);
const PAINT: Color = Color::hex(0xee6a4c);
const WHITE: Color = Color::hex(0xeff1f5);
const VIOLET: Color = Color::hex(0x383d5c);
const WATER: Color = Color::hex(0x23a39f);
const GLINT: Color = Color::hex(0x5ad2ba);
const FOAM: Color = Color::hex(0xbfece4);
const CREAM: Color = Color::hex(0xfff3da);
const FACE: Color = Color::hex(0xf2c49b);
const CHEEK: Color = Color::hex(0xf28a78);
const MOUTH: Color = Color::hex(0x8a3a2a);
const GOLD: Color = Color::hex(0xffdc5c);
const SHADE: Color = Color::rgba(0, 0, 0, 70);
/// A river bank in the shade, over the list of rounds, and what grows on it.
const BANK: Color = Color::hex(0x35553c);
const PINE: [Color; 2] = [Color::hex(0x24443a), Color::hex(0x2c4f3c)];
const SHORE: Color = Color::hex(0x7a7264);
const DEEP: Color = Color::hex(0x265a60);
const DEEP_GLINT: Color = Color::hex(0x33706f);
/// Over the round's own row of wins, which is on the bank here.
const LEAVES: Color = Color::rgba(20, 42, 30, 170);

/// The log between its painted ends, from its top to where the water has it.
pub const LOG: Rect = Rect::new(125.0, 66.0, 390.0, 235.0);
/// Its painted ends.
const ENDS: [Rect; 2] = [Rect::new(56.0, 66.0, 67.5, 235.0), Rect::new(516.5, 66.0, 67.5, 235.0)];
const ROW: f32 = 57.0;
/// The title's line, and how wide it may be.
const TITLE: f32 = 69.0;
const TITLE_SIZE: f32 = 32.0;
const TITLE_WIDE: f32 = 360.0;
const RIVER: f32 = 305.0;
/// The board on the water, with the wins or what the menu has to say.
pub const BOARD: Rect = Rect::new(129.0, 320.0, 382.0, 33.0);
/// The toys on the log: a seat, and where they stand.
const TOYS: [(usize, f32); 4] = [(0, 105.0), (2, 200.0), (3, 440.0), (5, 535.0)];

/// The colors of the engine's own panels, and where the rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0x4a2c32,
    row: 0x6b4434,
    chosen: 0x946240,
    edge: 0xf2dcae,
    ink: 0xfff3da,
    dim: 0xf2dcae,
    warn: 0xffdc5c,
    rows: Some(MenuRows { at: (125.0, 107.0), wide: 390.0, pitch: ROW, gap: 0.0, foot: 280.0 }),
};

/// `share` of the way from `from` to `to`.
fn mix(from: Color, to: Color, share: f32) -> Color {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share).round() as u8;
    Color::rgb(part(from.r, to.r), part(from.g, to.g), part(from.b, to.b))
}

/// A rect that is not moved to whole pixels, as `rect` is.
fn bar(d: &mut DrawList, x: f32, y: f32, w: f32, h: f32, color: Color) {
    d.polygon(&[vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)], color);
}

/// The largest size up to `size` at which `words`, bold, are no wider than
/// `room`.
fn fitted(words: &str, size: f32, room: f32) -> f32 {
    size * (room / bold_width(words, size).max(1.0)).min(1.0)
}

/// `words` with their middle at `at`.
fn centered(d: &mut DrawList, at: Vec2, words: &str, size: f32, color: Color) {
    let left = at.x - bold_width(words, size) / 2.0;
    d.bold_words(vec2(left, at.y - size / 2.0), words, size, color);
}

/// A side of the log: where it is, its wood, and how deep in the shade its
/// painted ends are.
struct Side {
    y: f32,
    high: f32,
    wood: Color,
    shade: f32,
}

/// The sides from the top of the log down: two over the rows, the rows, and as
/// many under them as reach the water. The one chosen has the sun, and the
/// others less of it the further off they are.
fn sides(menu: &MenuView) -> Vec<Side> {
    let mut sides = vec![Side { y: LOG.y, high: 20.0, wood: OVER[0], shade: 0.25 }, Side { y: LOG.y + 20.0, high: 21.0, wood: OVER[1], shade: 0.12 }];
    let chosen = menu.rows.iter().position(|row| row.chosen).unwrap_or(0);
    let mut foot = LOG.y + 41.0;
    for (at, row) in menu.rows.iter().enumerate() {
        let [_, y, _, high] = row.at;
        let (wood, shade) = [(PALE, 0.0), (WOOD, 0.1)].get(at.abs_diff(chosen)).copied().unwrap_or((BARK, 0.28));
        sides.push(Side { y, high, wood, shade });
        foot = y + high;
    }
    while foot < LOG.bottom() {
        let high = ROW.min(LOG.bottom() - foot);
        sides.push(Side { y: foot, high, wood: STUB, shade: 0.45 });
        foot += high;
    }
    sides
}

fn log(menu: &MenuView, d: &mut DrawList) {
    for (at, side) in sides(menu).iter().enumerate() {
        // A little over the next, which is drawn after it, so that no line of
        // the river is between two.
        let high = (side.high + 0.5).min(LOG.bottom() - side.y);
        for end in ENDS {
            bar(d, end.x, side.y, end.w, high, mix(PAINT, DARKEST, side.shade));
            bar(d, end.x + end.w * 0.36, side.y, end.w * 0.3, high, mix(WHITE, VIOLET, side.shade));
        }
        bar(d, LOG.x, side.y, LOG.w, high, side.wood);
        // The grain, left and right of the words.
        let grain = mix(side.wood, DARKEST, 0.16);
        for line in 0..8 {
            let near = (line * 37 + at * 53) % 48;
            let long = 26.0 + ((line * 29 + at * 17) % 44) as f32;
            let x = if line % 2 == 0 { LOG.x + 4.0 + near as f32 } else { LOG.right() - 4.0 - near as f32 - long };
            let y = side.y + 4.0 + ((line * 41 + at * 23) % 100) as f32 / 100.0 * (side.high - 8.0).max(0.0);
            bar(d, x, y, long, 1.5, grain);
        }
        let seam = mix(side.wood, DARKEST, 0.25);
        for x in [0.23, 0.74] {
            bar(d, LOG.x + LOG.w * x + (at % 3) as f32 * 13.0, side.y, 1.5, side.high, seam);
        }
        bar(d, LOG.x, side.y, LOG.w, 1.5, mix(side.wood, Color::WHITE, 0.3));
    }
}

fn rows(menu: &MenuView, d: &mut DrawList) {
    let chosen = menu.rows.iter().position(|row| row.chosen).unwrap_or(0);
    for (at, row) in menu.rows.iter().enumerate() {
        let [x, y, w, h] = row.at;
        let middle = vec2(x + w / 2.0, y + h / 2.0);
        let ink = [INK, DARKEST].get(at.abs_diff(chosen)).copied().unwrap_or(PALE);
        let words = match &row.value {
            Some(value) => format!("{}   < {value} >", row.words),
            None => row.words.clone(),
        };
        let size = fitted(&words, (h * 0.68).min(38.0), 250.0);
        centered(d, middle, &words, size, ink);
        if row.chosen {
            // An arrow from either side, clear of the longest words.
            let far = (bold_width(&words, size) / 2.0 + 18.0).max(150.0);
            let tall = (h * 0.21).min(12.0);
            for side in [-1.0, 1.0] {
                let tip = middle + vec2(side * (far - tall * 0.8), 0.0);
                let back = middle.x + side * (far + tall * 0.9);
                d.polygon(&[tip, vec2(back, middle.y - tall), vec2(back, middle.y + tall)], RED);
            }
        }
    }
}

/// A toy as it is looked at from the front, its boots at `foot`, in the shirt
/// and the hat of its seat.
struct Toy<'a> {
    d: &'a mut DrawList,
    foot: Vec2,
}

impl Toy<'_> {
    /// How large it is: its places below are in the pick's own pixels.
    const SCALE: f32 = 0.43;

    fn at(&self, x: f32, y: f32) -> Vec2 {
        self.foot + vec2(x, y) * Toy::SCALE
    }

    fn round(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
        let at = self.at(x, y);
        self.d.round_rect(Rect::new(at.x, at.y, w * Toy::SCALE, h * Toy::SCALE), radius * Toy::SCALE, color);
    }

    fn ball(&mut self, x: f32, y: f32, wide: f32, high: f32, color: Color) {
        let at = self.at(x, y);
        self.d.ellipse(at, wide * Toy::SCALE, high * Toy::SCALE, color);
    }

    fn poly(&mut self, points: &[(f32, f32)], color: Color) {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.d.polygon(&points, color);
    }

    /// An arm from the shoulder, `turn` from straight down.
    fn arm(&mut self, side: f32, turn: f32, color: Color) {
        let from = self.at(side * 26.0, -54.0);
        let (sin, cos) = trig::sin_cos(turn);
        let to = from + vec2(side * sin, cos) * (24.0 * Toy::SCALE);
        self.d.stroke(&[from, to], 16.0 * Toy::SCALE, color);
    }

    /// The upper half of a ball, for a cap.
    fn cap(&mut self, low: f32, wide: f32, high: f32, color: Color) {
        let half: Vec<(f32, f32)> = (0..=16)
            .map(|at| Vec2::from_angle(std::f32::consts::PI * (1.0 + at as f32 / 16.0)))
            .map(|way| (way.x * wide, low + way.y * high))
            .collect();
        self.poly(&half, color);
    }

    fn hat(&mut self, seat: usize, color: Color, dark: Color) {
        match seat {
            // A bobble hat.
            0 => {
                self.cap(-104.0, 33.0, 32.0, color);
                self.round(-35.0, -110.0, 70.0, 12.0, 6.0, CREAM);
                self.ball(0.0, -142.0, 11.0, 11.0, CREAM);
            }
            // A sun hat with a band.
            2 => {
                self.ball(0.0, -112.0, 48.0, 11.0, dark);
                self.ball(0.0, -114.0, 48.0, 10.0, color);
                self.round(-25.0, -144.0, 50.0, 32.0, 13.0, color);
                self.round(-25.0, -124.0, 50.0, 9.0, 1.0, RED);
            }
            // A hood with ears.
            3 => {
                for side in [-1.0, 1.0] {
                    self.poly(&[(side * 9.0, -128.0), (side * 31.0, -116.0), (side * 30.0, -152.0)], color);
                    self.poly(&[(side * 16.0, -128.0), (side * 27.0, -121.0), (side * 27.0, -143.0)], CHEEK);
                }
                self.cap(-102.0, 35.0, 35.0, color);
                self.round(-36.0, -107.0, 72.0, 8.0, 4.0, dark);
            }
            // A cap with a crest of spikes.
            _ => {
                for (x, y, tip) in [(-22.0, -122.0, (-34.0, -139.0)), (-9.0, -130.0, (-14.0, -153.0)), (9.0, -130.0, (14.0, -153.0)), (22.0, -122.0, (34.0, -139.0))] {
                    self.poly(&[(x - 9.0, y + 4.0), tip, (x + 9.0, y + 4.0)], GOLD);
                }
                self.poly(&[(-9.0, -132.0), (0.0, -158.0), (9.0, -132.0)], GOLD);
                self.cap(-104.0, 34.0, 33.0, color);
                self.round(-35.0, -110.0, 70.0, 9.0, 4.0, dark);
            }
        }
    }

    fn draw(&mut self, seat: usize, cheers: bool) {
        let color = COLORS[seat].0;
        let dark = mix(color, Color::hex(0x2a2250), 0.35);
        self.ball(0.0, 2.0, 34.0, 8.0, SHADE);
        for x in [-26.0, 5.0] {
            self.round(x, -14.0, 21.0, 16.0, 7.0, dark);
        }
        for side in [-1.0, 1.0] {
            self.arm(side, if cheers { 2.6 } else { 0.32 }, dark);
        }
        self.round(-29.0, -70.0, 58.0, 64.0, 24.0, color);
        self.round(-32.0, -122.0, 64.0, 58.0, 26.0, FACE);
        for side in [-1.0, 1.0] {
            self.ball(side * 12.0, -90.0, 4.5, 6.0, INK);
            self.ball(side * 21.0, -80.0, 5.0, 3.0, CHEEK);
        }
        let smile: Vec<(f32, f32)> = (0..=8).map(|at| Vec2::from_angle(std::f32::consts::PI * at as f32 / 8.0)).map(|way| (way.x * 6.0, -80.0 + way.y * 6.0)).collect();
        self.poly(&smile, MOUTH);
        self.hat(seat, color, dark);
    }
}

/// Whether the toy of `seat` has its arms up: who has won the most, or two of
/// them while nobody has won.
pub fn cheers(wins: &[u32], seat: usize) -> bool {
    match wins.iter().max() {
        Some(&most) if most > 0 => wins.get(seat) == Some(&most),
        _ => seat == 0 || seat == 3,
    }
}

/// A bank and a river behind the log, where the pick screen is under the menu:
/// its list is all words, which would show in pieces round the log.
fn bank(d: &mut DrawList) {
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    bar(d, 0.0, 0.0, wide, 70.0, BANK);
    for pine in 0..19 {
        let x = pine as f32 * 36.0 - 4.0;
        let foot = 56.0 + ((pine * 7) % 5) as f32 * 2.0;
        for tier in 0..3 {
            let (low, half) = (foot - tier as f32 * 16.0, 21.0 - tier as f32 * 4.0);
            d.polygon(&[vec2(x - half, low), vec2(x, low - 30.0), vec2(x + half, low)], PINE[pine % 2]);
        }
    }
    bar(d, 0.0, 68.0, wide, 5.0, SHORE);
    bar(d, 0.0, 73.0, wide, high - 73.0, DEEP);
    for wave in 0..14 {
        // Left and right of the log by turns.
        let x = if wave % 2 == 0 { 2.0 } else { 590.0 } + ((wave * 17) % 12) as f32;
        let y = 92.0 + wave as f32 * 15.0;
        d.polygon(&[vec2(x, y), vec2(x + 18.0, y - 2.0), vec2(x + 36.0, y + 1.0), vec2(x + 17.0, y + 2.0)], DEEP_GLINT);
    }
}

fn river(d: &mut DrawList) {
    let (wide, high) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
    bar(d, 0.0, RIVER, wide, high - RIVER, WATER);
    for wave in 0..16 {
        let x = ((wave * 173) % 1280) as f32 / 2.0;
        let y = 320.0 + ((wave * 37) % 70) as f32 / 2.0;
        d.polygon(&[vec2(x, y), vec2(x + 30.0, y - 3.0), vec2(x + 60.0, y + 1.0), vec2(x + 29.0, y + 3.0)], GLINT);
    }
}

/// Where the log meets the water, drawn over both.
fn foam(d: &mut DrawList) {
    for puff in 0..32 {
        let at = vec2(50.0 + puff as f32 * 17.5, LOG.bottom() + trig::sin(puff as f32 * 2.1) * 2.0);
        d.ellipse(at, 13.0, 8.5, if puff % 3 == 0 { FOAM } else { WHITE });
    }
}

/// The wins by seat in the round that is on, or no one's on the pick screen.
pub fn wins(world: &World) -> &[u32] {
    world.round().map_or(&[], |round| round.wins())
}

/// The board: what the menu says if it says something, and else everyone's
/// wins, yours with a white edge, or the round chosen on the pick screen.
fn board(world: &World, note: Option<&(String, bool)>, d: &mut DrawList) {
    d.round_rect(BOARD, 8.0, VIOLET);
    if let Some((note, warns)) = note {
        let size = fitted(note, 19.0, BOARD.w - 24.0);
        centered(d, BOARD.center(), note, size, if *warns { GOLD } else { WHITE });
        return;
    }
    if let Screen::Menu(Menu { chosen, .. }) = &world.screen {
        let title = CARDS.get(*chosen).map_or("", |card| card.title);
        centered(d, BOARD.center(), title, fitted(title, 19.0, BOARD.w - 24.0), WHITE);
        return;
    }
    let middle = BOARD.y + BOARD.h / 2.0;
    for (seat, won) in wins(world).iter().enumerate().take(SEATS) {
        let x = BOARD.x + 10.0 + seat as f32 * 46.0;
        if seat == 0 {
            d.round_rect(Rect::new(x - 2.5, middle - 11.5, 23.0, 23.0), 5.0, Color::WHITE);
        }
        d.round_rect(Rect::new(x, middle - 9.0, 18.0, 18.0), 3.5, COLORS[seat].0);
        let won = won.to_string();
        centered(d, vec2(x + 31.0, middle), &won, fitted(&won, 20.0, 20.0), WHITE);
    }
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    match world.round() {
        Some(_) => bar(d, 150.0, 0.0, 340.0, 36.0, LEAVES),
        None => bank(d),
    }
    river(d);
    log(menu, d);
    let size = fitted(&menu.title, TITLE_SIZE, TITLE_WIDE);
    centered(d, vec2(LOG.center().x, TITLE + TITLE_SIZE / 2.0), &menu.title, size, DARKEST);
    rows(menu, d);
    foam(d);
    let won = wins(world);
    for (seat, x) in TOYS {
        Toy { d, foot: vec2(x, LOG.y + 2.0) }.draw(seat, cheers(won, seat));
    }
    board(world, menu.note.as_ref(), d);
}
