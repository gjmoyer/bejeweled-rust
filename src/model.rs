use bevy::math::Vec2;
use bevy::prelude::Color;

use crate::board::Pos;

pub const WINDOW_W: f32 = 1600.0;
pub const WINDOW_H: f32 = 1000.0;
pub const CELL: f32 = 92.0;
pub const GEM_SIZE: f32 = 88.0;
pub const BOARD_CENTER: Vec2 = Vec2::new(-290.0, -30.0);
pub const BOARD_PX: f32 = CELL * 8.0;
pub const HUD_CENTER: Vec2 = Vec2::new(455.0, -18.0);

pub fn cell_center(pos: Pos) -> Vec2 {
    BOARD_CENTER + Vec2::new((pos.col as f32 - 3.5) * CELL, (3.5 - pos.row as f32) * CELL)
}

pub fn cell_at(world: Vec2) -> Option<Pos> {
    let local = world - BOARD_CENTER;
    // Cell centres sit at half-step offsets (…, -3.5, -2.5, …).  Using floor
    // with 3.5 here would make the left/top half of every gem select its
    // neighbour; rounding puts the entire cell around its own centre.
    let col = (local.x / CELL + 3.5).round() as i32;
    let row = (3.5 - local.y / CELL).round() as i32;
    if (0..8).contains(&col) && (0..8).contains(&row) {
        Some(Pos::new(row as usize, col as usize))
    } else {
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Classic,
    Lightning,
    Zen,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Classic, Mode::Lightning, Mode::Zen];

    pub fn index(self) -> usize {
        match self {
            Mode::Classic => 0,
            Mode::Lightning => 1,
            Mode::Zen => 2,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Mode::Classic => "CLASSIC",
            Mode::Lightning => "LIGHTNING",
            Mode::Zen => "ZEN",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            Mode::Classic => "THE TIMELESS QUEST",
            Mode::Lightning => "SIXTY SECONDS OF FIRE",
            Mode::Zen => "ENDLESS · NO GAME OVER",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Mode::Classic => "Fill the level bar and chase\nthe highest score you can.",
            Mode::Lightning => "Match fast, collect Time Gems\nand keep the clock alive.",
            Mode::Zen => "Endless play with no game over.\nNo moves? The board reshuffles.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Menu,
    Playing,
    Paused,
    GameOver,
}

impl Screen {
    pub fn shows_board(self) -> bool {
        matches!(self, Screen::Playing | Screen::Paused | Screen::GameOver)
    }

    pub fn shows_hud(self) -> bool {
        self == Screen::Playing
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Menu,
    Game,
}

/// Occasional deep announcer lines. The clips live outside the synthesizer's
/// generated bank so they can be regenerated independently with `scripts/generate_voice.sh`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoiceLine {
    Good,
    Excellent,
    Spectacular,
    Unbelievable,
    FlameGem,
    StarGem,
    Hypercube,
    TimeBonus,
    Fight,
    FinishIt,
    LevelComplete,
    GameOver,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Start(Mode),
    Resume,
    Restart,
    Menu,
    Pause,
    Hint,
    ToggleSound,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sfx {
    Click,
    Hover,
    Select,
    Swap,
    Invalid,
    Hint,
    Match0,
    Match1,
    Match2,
    Match3,
    Match4,
    Match5,
    Match6,
    Cascade,
    Flame,
    Star,
    Hyper,
    LevelUp,
    GameOver,
    Clock,
    Tick,
    Shuffle,
    Start,
    Land0,
    Land1,
    Land2,
}

pub fn format_score(score: u64) -> String {
    let s = score.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*ch as char);
    }
    out
}

pub fn format_time(seconds: f32) -> String {
    let s = seconds.max(0.0).ceil() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

pub fn smoothstep01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_out_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let c1 = 1.70158;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn color_gold() -> Color {
    Color::srgb(0.96, 0.80, 0.45)
}

pub fn color_cream() -> Color {
    Color::srgb(0.98, 0.95, 0.87)
}

pub fn color_ice() -> Color {
    Color::srgb(0.66, 0.82, 1.0)
}

pub fn color_muted() -> Color {
    Color::srgba(0.70, 0.78, 0.93, 0.93)
}

pub fn color_dark() -> Color {
    Color::srgb(0.035, 0.045, 0.09)
}

pub fn color_red() -> Color {
    Color::srgb(1.0, 0.32, 0.36)
}

pub fn color_cyan() -> Color {
    Color::srgb(0.45, 0.92, 1.0)
}

pub fn color_green() -> Color {
    Color::srgb(0.40, 1.0, 0.65)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_coordinates_round_to_the_clicked_cell() {
        for row in 0..8 {
            for col in 0..8 {
                let p = Pos::new(row, col);
                assert_eq!(cell_at(cell_center(p)), Some(p));
                // Points in the left and top halves of a gem must not select its
                // neighbour (the original click-offset bug).
                assert_eq!(
                    cell_at(cell_center(p) + Vec2::new(-CELL * 0.45, 0.0)),
                    Some(p)
                );
                assert_eq!(
                    cell_at(cell_center(p) + Vec2::new(0.0, CELL * 0.45)),
                    Some(p)
                );
                assert_eq!(
                    cell_at(cell_center(p) + Vec2::new(CELL * 0.45, -CELL * 0.45)),
                    Some(p)
                );
            }
        }
    }

    #[test]
    fn cell_at_rejects_outside_the_board() {
        assert_eq!(cell_at(BOARD_CENTER + Vec2::new(-400.0, 0.0)), None);
        assert_eq!(cell_at(BOARD_CENTER + Vec2::new(400.0, 0.0)), None);
        assert_eq!(cell_at(BOARD_CENTER + Vec2::new(0.0, 400.0)), None);
        assert_eq!(cell_at(BOARD_CENTER + Vec2::new(0.0, -400.0)), None);
    }
}
