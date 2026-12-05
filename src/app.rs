//! Game state, board presentation and the main update loop.

use std::f32::consts::TAU;
use std::fs;
use std::path::PathBuf;

use bevy::asset::AssetPlugin;
use bevy::audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume};
use bevy::core_pipeline::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, SystemCursorIcon, WindowFocused, WindowResolution};
use bevy::winit::cursor::CursorIcon;

use crate::art::{self, Art, GEM_PALETTES};
use crate::audio::{self, AudioAssets};
use crate::board::*;
use crate::fx::{self, Shake};
use crate::hud::{self, UiActions, UiPointer};
use crate::model::*;

#[derive(Resource, Clone, Copy)]
pub struct Launch {
    pub seed: u64,
    pub mode: Option<Mode>,
    pub demo: bool,
    pub muted: bool,
    pub regen_audio: bool,
    pub showcase: bool,
    pub lightning_seconds: Option<f32>,
    pub no_auto_pause: bool,
}

#[derive(Resource, Clone, Copy)]
pub struct Stage {
    pub board_root: Entity,
}

#[derive(Resource)]
pub struct Game {
    pub screen: Screen,
    pub mode: Mode,
    pub phase: Phase,
    pub board: Board,
    pub views: [[Option<Entity>; N]; N],
    pub rng: Rng,
    pub score: u64,
    pub shown_score: f32,
    pub best: [u64; 3],
    pub record_at_start: u64,
    pub new_best: bool,
    pub level: u32,
    pub level_base: u64,
    pub goal: u64,
    pub time_left: f32,
    pub lightning_start: f32,
    pub last_tick: i32,
    pub cascade: u32,
    pub best_cascade: u32,
    pub gems_cleared: u64,
    pub moves: u64,
    pub clock_charge: u32,
    pub voice_cooldown: f32,
    pub intro_announced: bool,
    pub chain_max_cascade: u32,
    pub chain_clears: u32,
    pub chain_clocks: u32,
    pub chain_special: Option<Special>,
    pub land_sound_played: bool,
    pub selected: Option<Pos>,
    pub cursor: Pos,
    pub hover: Option<Pos>,
    pub press_cell: Option<Pos>,
    pub press_screen: Option<Vec2>,
    pub drag_target: Option<Pos>,
    pub hint: Option<(Pos, Pos)>,
    pub idle: f32,
    pub muted: bool,
    pub toast: Option<(String, f32)>,
    pub banner_timer: f32,
    pub banner_total: f32,
    pub banner_title: String,
    pub banner_sub: String,
    pub over_reason: String,
    pub demo: bool,
    pub showcase: bool,
    pub no_auto_pause: bool,
    pub demo_timer: f32,
    pub keyboard_focus: bool,
    pub keyboard_swap: Option<(Pos, Pos)>,
    pub last_mouse: Option<Vec2>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Intro { t: f32 },
    Idle,
    Swap { a: Pos, b: Pos, t: f32, back: bool },
    Clearing { t: f32 },
    Falling { settle: f32 },
    LevelUp { t: f32, spawned: bool },
    Shuffling { t: f32, spawned: bool },
}

#[derive(Clone, Copy)]
struct Save {
    best: [u64; 3],
    muted: bool,
}

#[derive(Resource, Default)]
struct MusicState {
    track: Option<Track>,
    entity: Option<Entity>,
}

#[derive(Component)]
struct MusicTag;

#[derive(Component)]
struct MusicFade {
    to: f32,
    t: f32,
    dur: f32,
    despawn: bool,
}

#[derive(Component)]
struct SelectionAura;

#[derive(Component)]
struct DragAura;

#[derive(Component)]
struct HoverMarker;

#[derive(Component)]
struct HintMarker(usize);

#[derive(Component)]
struct FlameRing {
    color: usize,
    offset: usize,
    frame: usize,
    fps: f32,
    alpha: f32,
}

#[derive(Component)]
struct PortalFx {
    t: f32,
    dur: f32,
    spin: f32,
}

#[derive(Component)]
struct SuckIn {
    start: Vec2,
    center: Vec2,
    t: f32,
    delay: f32,
    dur: f32,
    spin: f32,
}

#[derive(Component)]
struct Dust {
    vel: Vec2,
    base: [f32; 3],
    alpha: f32,
    phase: f32,
    twinkle: f32,
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum GameSet {
    Core,
    Present,
    Fx,
}

pub fn run(launch: Launch) -> App {
    let mut app = App::new();
    app.insert_resource(launch)
        .insert_resource(ClearColor(Color::srgb(0.01, 0.012, 0.03)))
        .init_resource::<Shake>()
        .init_resource::<UiActions>()
        .init_resource::<UiPointer>()
        .init_resource::<MusicState>()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: crate::assets_dir().to_string_lossy().to_string(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Bejeweled — Rust Edition".into(),
                        resolution: WindowResolution::new(WINDOW_W, WINDOW_H),
                        resizable: true,
                        present_mode: bevy::window::PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, (art::setup_art, load_audio, setup_scene).chain())
        .add_systems(
            Update,
            (
                hud::handle_clicks,
                handle_keyboard,
                auto_pause_on_focus_loss,
                handle_ui_actions,
                handle_board_input,
                demo_driver,
                update_phase,
                update_shown_score,
                sync_music,
                update_music,
                sync_board_visibility,
                cleanup_menu_fx,
            )
                .chain()
                .in_set(GameSet::Core),
        )
        .add_systems(
            Update,
            (
                update_board_visuals,
                hud::sync_visibility,
                hud::update_labels,
                hud::update_mode_hud,
                hud::update_bar,
                hud::animate_endless_band,
                hud::animate_banner,
                hud::update_danger,
                resize_camera,
                update_cursor,
                update_dust,
            )
                .chain()
                .in_set(GameSet::Present)
                .after(GameSet::Core),
        )
        .add_systems(
            Update,
            (
                animate_flame_rings,
                update_portal_fx,
                update_suck_ins,
                fx::update_particles,
                fx::update_shockwaves,
                fx::update_float_text,
                fx::update_vanishing,
                fx::update_spawn_pop,
                fx::update_falls,
                play_gem_landings,
                fx::update_tweens,
                fx::update_squash,
                fx::update_decorative,
                fx::update_pulse_alpha,
                fx::update_camera_shake,
                fx::update_screen_flash,
            )
                .chain()
                .in_set(GameSet::Fx)
                .after(GameSet::Present),
        );
    app
}

fn load_audio(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(AudioAssets::load(&assets));
}

fn setup_scene(
    mut commands: Commands,
    art: Res<Art>,
    audio: Res<AudioAssets>,
    launch: Res<Launch>,
) {
    commands.spawn((
        Camera2d,
        Camera {
            hdr: true,
            ..default()
        },
        Bloom {
            intensity: 0.17,
            low_frequency_boost: 0.10,
            low_frequency_boost_curvature: 0.7,
            high_pass_frequency: 1.0,
            prefilter: BloomPrefilter {
                threshold: 0.90,
                threshold_softness: 0.60,
            },
            composite_mode: BloomCompositeMode::Additive,
            ..default()
        },
        Tonemapping::TonyMcMapface,
        Msaa::Sample4,
    ));

    commands.spawn((
        Sprite {
            image: art.background.clone(),
            custom_size: Some(Vec2::new(2200.0, 1400.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -900.0),
    ));

    // Slow nebula lights.
    let orbs = [
        (
            Vec2::new(-560.0, 240.0),
            Color::srgba(0.24, 0.16, 0.75, 0.16),
            1100.0,
            0.13,
            0.0,
        ),
        (
            Vec2::new(620.0, -320.0),
            Color::srgba(0.08, 0.35, 0.65, 0.13),
            1000.0,
            0.11,
            2.4,
        ),
        (
            Vec2::new(350.0, 360.0),
            Color::srgba(0.45, 0.12, 0.30, 0.10),
            920.0,
            0.09,
            4.4,
        ),
    ];
    for (pos, color, size, amount, phase) in orbs {
        commands.spawn((
            Sprite {
                image: art.glow.clone(),
                custom_size: Some(Vec2::splat(size)),
                color,
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, -875.0),
            fx::PulseAlpha {
                base: color,
                amount,
                speed: 0.22,
                phase,
            },
            fx::Bob {
                base: pos,
                amp: 26.0,
                speed: 0.035,
                phase,
                spin: 0.0,
                breathe: 0.015,
            },
        ));
    }

    // Drifting dust.
    let mut dust_rng = Rng::new(launch.seed ^ 0xD057);
    for i in 0..48 {
        let pos = Vec2::new(
            dust_rng.range(-1080.0, 1080.0),
            dust_rng.range(-690.0, 690.0),
        );
        let size = dust_rng.range(4.0, 18.0);
        let warm = dust_rng.chance(0.55);
        let base = if warm {
            [1.0, 0.82, 0.55]
        } else {
            [0.55, 0.75, 1.0]
        };
        commands.spawn((
            Sprite {
                image: art.glow.clone(),
                custom_size: Some(Vec2::splat(size)),
                color: Color::srgba(base[0], base[1], base[2], 0.2),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, -840.0),
            Dust {
                vel: Vec2::new(dust_rng.range(-5.0, 5.0), dust_rng.range(3.0, 12.0)),
                base,
                alpha: dust_rng.range(0.06, 0.28),
                phase: dust_rng.range(0.0, TAU),
                twinkle: dust_rng.range(0.2, 1.1),
            },
            Name::new(format!("Dust{i}")),
        ));
    }

    // Board frame and playfield.
    let board_root = commands
        .spawn((
            Name::new("BoardRoot"),
            Transform::default(),
            GlobalTransform::default(),
            Visibility::Hidden,
        ))
        .id();

    let shadow = commands
        .spawn((
            Sprite {
                image: art.glow.clone(),
                custom_size: Some(Vec2::splat(1060.0)),
                color: Color::srgba(0.0, 0.0, 0.0, 0.62),
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y - 18.0, -40.0),
        ))
        .id();
    commands.entity(shadow).set_parent(board_root);

    let glow = commands
        .spawn((
            Sprite {
                image: art.glow.clone(),
                custom_size: Some(Vec2::splat(1020.0)),
                color: Color::srgba(0.16, 0.32, 0.78, 0.16),
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, -35.0),
            fx::PulseAlpha {
                base: Color::srgba(0.16, 0.32, 0.78, 0.16),
                amount: 0.03,
                speed: 0.4,
                phase: 1.0,
            },
        ))
        .id();
    commands.entity(glow).set_parent(board_root);

    let frame = commands
        .spawn((
            Sprite {
                image: art.frame.clone(),
                custom_size: Some(Vec2::splat(860.0)),
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, -20.0),
        ))
        .id();
    commands.entity(frame).set_parent(board_root);

    let floor = commands
        .spawn((
            Sprite {
                image: art.floor.clone(),
                custom_size: Some(Vec2::splat(760.0)),
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, -15.0),
        ))
        .id();
    commands.entity(floor).set_parent(board_root);

    // Selection, cell hover and hint auras.
    commands
        .spawn((
            Sprite {
                image: art.selection.clone(),
                custom_size: Some(Vec2::splat(132.0)),
                color: Color::WHITE,
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, 12.0),
            Visibility::Hidden,
            SelectionAura,
        ))
        .set_parent(board_root);
    commands
        .spawn((
            Sprite {
                image: art.selection.clone(),
                custom_size: Some(Vec2::splat(132.0)),
                color: Color::srgba(0.68, 0.92, 1.0, 0.95),
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, 11.5),
            Visibility::Hidden,
            DragAura,
        ))
        .set_parent(board_root);
    commands
        .spawn((
            Sprite {
                image: art.glow.clone(),
                custom_size: Some(Vec2::splat(104.0)),
                color: Color::srgba(0.55, 0.85, 1.0, 0.22),
                ..default()
            },
            Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, 11.0),
            Visibility::Hidden,
            HoverMarker,
        ))
        .set_parent(board_root);
    for i in 0..2 {
        commands
            .spawn((
                Sprite {
                    image: art.hint.clone(),
                    custom_size: Some(Vec2::splat(120.0)),
                    color: Color::srgba(0.62, 0.92, 1.0, 0.75),
                    ..default()
                },
                Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, 12.5),
                Visibility::Hidden,
                HintMarker(i),
            ))
            .set_parent(board_root);
    }

    let roots = hud::build_ui(&mut commands, &art);
    commands.insert_resource(roots);

    let save = load_save();
    let mode = launch.mode.unwrap_or(Mode::Classic);
    let best = save.best;
    let mut game = Game {
        screen: Screen::Menu,
        mode,
        phase: Phase::Idle,
        board: Board::new(),
        views: [[None; N]; N],
        rng: Rng::new(launch.seed),
        score: 0,
        shown_score: 0.0,
        best,
        record_at_start: best[mode.index()],
        new_best: false,
        level: 1,
        level_base: 0,
        goal: goal_for_level(1),
        time_left: launch.lightning_seconds.unwrap_or(60.0),
        lightning_start: launch.lightning_seconds.unwrap_or(60.0),
        last_tick: 60,
        cascade: 0,
        best_cascade: 0,
        gems_cleared: 0,
        moves: 0,
        clock_charge: 0,
        voice_cooldown: 1.5,
        intro_announced: false,
        chain_max_cascade: 0,
        chain_clears: 0,
        chain_clocks: 0,
        chain_special: None,
        land_sound_played: false,
        selected: None,
        cursor: Pos::new(3, 3),
        hover: None,
        press_cell: None,
        press_screen: None,
        drag_target: None,
        hint: None,
        idle: 0.0,
        muted: save.muted || launch.muted,
        toast: None,
        banner_timer: 0.0,
        banner_total: 1.0,
        banner_title: String::new(),
        banner_sub: String::new(),
        over_reason: String::new(),
        demo: launch.demo,
        showcase: launch.showcase,
        no_auto_pause: launch.no_auto_pause,
        demo_timer: 0.75,
        keyboard_focus: false,
        keyboard_swap: None,
        last_mouse: None,
    };

    if let Some(mode) = launch.mode {
        begin_mode(&mut game, &mut commands, &art, &audio, board_root, mode);
    }

    commands.insert_resource(Stage { board_root });
    commands.insert_resource(game);
}

fn goal_for_level(level: u32) -> u64 {
    2200 + (level.saturating_sub(1) as u64) * 900
}

fn special_rank(special: Special) -> u8 {
    match special {
        Special::Hyper => 3,
        Special::Star => 2,
        Special::Flame => 1,
        _ => 0,
    }
}

/// Called once when a player-triggered cascade has completely settled. The
/// announcer is deliberately stingy: a multi-second cooldown plus probability
/// checks keep it from talking over every match.
fn maybe_praise(game: &mut Game, commands: &mut Commands, audio: &AudioAssets) {
    if !game.muted && game.voice_cooldown <= 0.0 {
        let max_cascade = game.chain_max_cascade;
        let clears = game.chain_clears;
        let mut line = if max_cascade >= 5 || clears >= 20 {
            Some(VoiceLine::Unbelievable)
        } else if max_cascade >= 4 || clears >= 13 {
            Some(VoiceLine::Spectacular)
        } else if max_cascade >= 3 || clears >= 8 {
            Some(VoiceLine::Excellent)
        } else if max_cascade >= 2 || clears >= 6 {
            Some(VoiceLine::Good)
        } else {
            None
        };

        if line.is_none() {
            line = match game.chain_special {
                Some(Special::Hyper) => Some(VoiceLine::Hypercube),
                Some(Special::Star) => Some(VoiceLine::StarGem),
                Some(Special::Flame) => Some(VoiceLine::FlameGem),
                _ => None,
            };
        }
        if line.is_none() && game.chain_clocks > 0 {
            line = Some(VoiceLine::TimeBonus);
        }

        if let Some(line) = line {
            let chance = match line {
                VoiceLine::Unbelievable | VoiceLine::Spectacular => 1.0,
                VoiceLine::Excellent => 0.75,
                VoiceLine::Good | VoiceLine::TimeBonus => 0.55,
                _ => 0.40,
            };
            if game.rng.chance(chance) {
                audio::play_voice(commands, audio, line, 0.78);
                game.voice_cooldown = match line {
                    VoiceLine::Unbelievable | VoiceLine::Spectacular => 7.0,
                    VoiceLine::Excellent => 6.0,
                    VoiceLine::TimeBonus => 4.0,
                    _ => 5.5,
                };
            }
        }
    }
    game.chain_max_cascade = 0;
    game.chain_clears = 0;
    game.chain_clocks = 0;
    game.chain_special = None;
}

fn begin_mode(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    audio: &AudioAssets,
    board_root: Entity,
    mode: Mode,
) {
    despawn_views(game, commands);
    game.screen = Screen::Playing;
    game.mode = mode;
    game.phase = Phase::Intro { t: 0.0 };
    game.score = 0;
    game.shown_score = 0.0;
    game.record_at_start = game.best[mode.index()];
    game.level = 1;
    game.level_base = 0;
    game.goal = goal_for_level(1);
    game.time_left = game.lightning_start;
    game.last_tick = game.time_left.ceil() as i32;
    game.cascade = 0;
    game.best_cascade = 0;
    game.gems_cleared = 0;
    game.moves = 0;
    game.clock_charge = 0;
    game.voice_cooldown = 1.5;
    game.intro_announced = false;
    game.chain_max_cascade = 0;
    game.chain_clears = 0;
    game.chain_clocks = 0;
    game.chain_special = None;
    game.land_sound_played = false;
    game.selected = None;
    game.press_cell = None;
    game.press_screen = None;
    game.drag_target = None;
    game.hint = None;
    game.idle = 0.0;
    game.hover = None;
    game.keyboard_focus = false;
    game.keyboard_swap = None;
    game.over_reason.clear();
    game.new_best = false;
    game.toast = None;
    game.board = Board::new_random(&mut game.rng);
    game.views = [[None; N]; N];
    game.demo_timer = 0.8;
    game.banner_title = mode.name().to_string();
    game.banner_sub = mode.tagline().to_string();
    game.banner_timer = 1.7;
    game.banner_total = 1.7;
    game.mode = mode;

    if game.showcase {
        let specials = [
            (Pos::new(1, 2), Special::Flame),
            (Pos::new(2, 4), Special::Star),
            (Pos::new(4, 4), Special::Hyper),
            (Pos::new(6, 5), Special::Clock),
        ];
        for (p, special) in specials {
            if let Some(mut gem) = game.board.gem(p) {
                gem.special = special;
                game.board.set(p, Some(gem));
            }
        }
    }

    spawn_board(game, commands, art, board_root, true);
    if !game.muted {
        audio::play_sfx(commands, audio, Sfx::Start, 0.5, 1.0);
    }
}

fn spawn_board(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    board_root: Entity,
    cascade_in: bool,
) {
    for p in Board::all_positions() {
        let Some(gem) = game.board.gem(p) else {
            continue;
        };
        let delay = if cascade_in {
            p.row as f32 * 0.025 + p.col as f32 * 0.007
        } else {
            0.0
        };
        let e = spawn_gem(commands, art, board_root, p, gem, Some(delay), true);
        game.views[p.row][p.col] = Some(e);
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_gem(
    commands: &mut Commands,
    art: &Art,
    board_root: Entity,
    pos: Pos,
    gem: Gem,
    pop_delay: Option<f32>,
    overshoot: bool,
) -> Entity {
    let center = cell_center(pos);
    let texture = if gem.special == Special::Hyper {
        art.hyper.clone()
    } else {
        art.gems[gem.color.index()].clone()
    };
    let z = 20.0 + pos.row as f32 * 0.002;
    let mut e = commands.spawn((
        Sprite {
            image: texture,
            custom_size: Some(Vec2::splat(if gem.special == Special::Hyper {
                98.0
            } else {
                GEM_SIZE
            })),
            color: Color::WHITE,
            ..default()
        },
        Transform::from_xyz(center.x, center.y, z),
    ));
    if let Some(delay) = pop_delay {
        e.insert(fx::SpawnPop {
            t: 0.0,
            delay,
            overshoot,
            base_y: center.y,
            drop: 0.0,
        });
    }
    let id = e.id();
    match gem.special {
        Special::Flame => {
            let color_index = gem.color.index();
            let frame_count = art.flame_rings[color_index].len();
            let ring_offset = pos.index() % frame_count.max(1);
            commands.entity(id).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.glow.clone(),
                        custom_size: Some(Vec2::splat(142.0)),
                        color: Color::srgba(1.0, 0.30, 0.03, 0.14),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, -0.45),
                    fx::PulseAlpha {
                        base: Color::srgba(1.0, 0.30, 0.03, 0.14),
                        amount: 0.04,
                        speed: 4.5,
                        phase: pos.index() as f32 * 0.6,
                    },
                ));
                parent.spawn((
                    Sprite {
                        image: art.flame_rings[color_index][ring_offset].clone(),
                        custom_size: Some(Vec2::splat(art::FLAME_RING_SIZE)),
                        color: Color::srgba(1.0, 1.0, 1.0, 0.95),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.48),
                    FlameRing {
                        color: color_index,
                        offset: ring_offset,
                        frame: ring_offset,
                        fps: 13.0,
                        alpha: 0.95,
                    },
                ));
            });
        }
        Special::Star => {
            commands.entity(id).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.star_badge.clone(),
                        custom_size: Some(Vec2::splat(72.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.4),
                    fx::Spin { speed: 0.6 },
                ));
            });
        }
        Special::Clock => {
            commands.entity(id).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.clock_badge.clone(),
                        custom_size: Some(Vec2::splat(54.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.4),
                ));
            });
        }
        Special::Hyper => {
            commands.entity(id).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.hyper_halo.clone(),
                        custom_size: Some(Vec2::splat(168.0)),
                        color: Color::srgba(1.0, 1.0, 1.0, 0.6),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, -0.2),
                    fx::Spin { speed: 0.45 },
                ));
            });
        }
        Special::None => {}
    }
    commands.entity(id).set_parent(board_root);
    id
}

fn attach_special_overlay(commands: &mut Commands, art: &Art, entity: Entity, special: Special) {
    match special {
        Special::Clock => {
            commands.entity(entity).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.clock_badge.clone(),
                        custom_size: Some(Vec2::splat(54.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.4),
                ));
            });
        }
        Special::Flame => {
            commands.entity(entity).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.flame_badge.clone(),
                        custom_size: Some(Vec2::splat(74.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.4),
                ));
            });
        }
        Special::Star => {
            commands.entity(entity).with_children(|parent| {
                parent.spawn((
                    Sprite {
                        image: art.star_badge.clone(),
                        custom_size: Some(Vec2::splat(72.0)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, 0.4),
                    fx::Spin { speed: 0.6 },
                ));
            });
        }
        _ => {}
    }
}

fn despawn_views(game: &mut Game, commands: &mut Commands) {
    for p in Board::all_positions() {
        if let Some(e) = game.views[p.row][p.col].take() {
            commands.entity(e).despawn_recursive();
        }
    }
    game.views = [[None; N]; N];
}

fn auto_pause_on_focus_loss(mut events: EventReader<WindowFocused>, mut game: ResMut<Game>) {
    if game.demo || game.no_auto_pause {
        events.clear();
        return;
    }
    for event in events.read() {
        if !event.focused && game.screen == Screen::Playing {
            game.screen = Screen::Paused;
            game.selected = None;
            game.hint = None;
            game.press_cell = None;
            game.press_screen = None;
            game.drag_target = None;
            save_game(&game);
        }
    }
}

fn handle_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Game>,
    mut actions: ResMut<UiActions>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        actions.0.push(Action::ToggleSound);
    }
    match game.screen {
        Screen::Menu => {
            if keys.just_pressed(KeyCode::Enter) {
                actions.0.push(Action::Start(Mode::Classic));
            }
            if keys.just_pressed(KeyCode::Digit1) {
                actions.0.push(Action::Start(Mode::Classic));
            }
            if keys.just_pressed(KeyCode::Digit2) {
                actions.0.push(Action::Start(Mode::Lightning));
            }
            if keys.just_pressed(KeyCode::Digit3) {
                actions.0.push(Action::Start(Mode::Zen));
            }
        }
        Screen::Playing => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
                actions.0.push(Action::Pause);
            }
            if keys.just_pressed(KeyCode::KeyH) {
                actions.0.push(Action::Hint);
            }
            if game.phase == Phase::Idle {
                let mut moved = false;
                if keys.just_pressed(KeyCode::ArrowLeft) {
                    game.cursor.col = game.cursor.col.saturating_sub(1);
                    moved = true;
                }
                if keys.just_pressed(KeyCode::ArrowRight) {
                    game.cursor.col = (game.cursor.col + 1).min(N - 1);
                    moved = true;
                }
                if keys.just_pressed(KeyCode::ArrowUp) {
                    game.cursor.row = game.cursor.row.saturating_sub(1);
                    moved = true;
                }
                if keys.just_pressed(KeyCode::ArrowDown) {
                    game.cursor.row = (game.cursor.row + 1).min(N - 1);
                    moved = true;
                }
                if moved {
                    game.keyboard_focus = true;
                    game.hover = Some(game.cursor);
                    game.idle = 0.0;
                }
                if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                    match game.selected {
                        None => {
                            game.selected = Some(game.cursor);
                            game.idle = 0.0;
                        }
                        Some(sel) if sel == game.cursor => {
                            game.selected = None;
                        }
                        Some(sel) if sel.is_adjacent(game.cursor) => {
                            game.keyboard_swap = Some((sel, game.cursor));
                        }
                        Some(_) => {
                            game.selected = Some(game.cursor);
                        }
                    }
                }
            }
        }
        Screen::Paused => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
                actions.0.push(Action::Resume);
            }
            if keys.just_pressed(KeyCode::KeyR) {
                actions.0.push(Action::Restart);
            }
        }
        Screen::GameOver => {
            if keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Enter) {
                actions.0.push(Action::Restart);
            }
            if keys.just_pressed(KeyCode::Escape) {
                actions.0.push(Action::Menu);
            }
        }
    }
}

const DRAG_THRESHOLD: f32 = 12.0;

/// Convert a screen-space drag into the adjacent board cell the player is
/// pointing at. Prefer the cell under the pointer when it is adjacent, then fall
/// back to the dominant drag axis so releasing slightly outside the board still
/// feels right.
fn drag_target_for(start: Pos, delta: Vec2, under_pointer: Option<Pos>) -> Option<Pos> {
    if let Some(cell) = under_pointer {
        if cell == start {
            // Returning to the origin cancels a drag; fall through to the click
            // path on release instead of suddenly swapping on a small jitter.
            return None;
        }
        if cell.is_adjacent(start) {
            return Some(cell);
        }
    }
    if delta.length() < DRAG_THRESHOLD {
        return None;
    }
    let (dr, dc) = if delta.x.abs() > delta.y.abs() {
        (0, if delta.x > 0.0 { 1 } else { -1 })
    } else {
        // Screen y grows downward, which is increasing row.
        (if delta.y > 0.0 { 1 } else { -1 }, 0)
    };
    let row = start.row as i32 + dr;
    let col = start.col as i32 + dc;
    if (0..N as i32).contains(&row) && (0..N as i32).contains(&col) {
        Some(Pos::new(row as usize, col as usize))
    } else {
        None
    }
}

fn handle_board_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    art: Res<Art>,
    audio: Res<AudioAssets>,
) {
    let cursor_screen = windows.get_single().ok().and_then(|w| w.cursor_position());
    let cursor_world = cursor_screen.and_then(|p| {
        camera
            .get_single()
            .ok()
            .and_then(|(cam, tf)| cam.viewport_to_world_2d(tf, p).ok())
    });
    let mouse_cell = cursor_world.and_then(cell_at);
    let mouse_moved = match (cursor_world, game.last_mouse) {
        (Some(now), Some(prev)) => now.distance(prev) > 0.5,
        (Some(_), None) => true,
        _ => false,
    };
    if let Some(cw) = cursor_world {
        game.last_mouse = Some(cw);
    }

    if game.screen != Screen::Playing {
        game.press_cell = None;
        game.press_screen = None;
        game.drag_target = None;
        return;
    }
    if let Some(cell) = mouse_cell {
        if mouse_moved || mouse.just_pressed(MouseButton::Left) || !game.keyboard_focus {
            game.hover = Some(cell);
            game.keyboard_focus = false;
            game.cursor = cell;
        }
    } else if game.keyboard_focus {
        game.hover = Some(game.cursor);
    } else {
        game.hover = None;
    }

    if game.phase != Phase::Idle {
        game.press_cell = None;
        game.press_screen = None;
        game.drag_target = None;
        return;
    }

    if mouse.just_pressed(MouseButton::Left) {
        if let (Some(cell), Some(screen)) = (mouse_cell, cursor_screen) {
            game.press_cell = Some(cell);
            game.press_screen = Some(screen);
            game.drag_target = None;
            game.idle = 0.0;
        } else {
            game.press_cell = None;
            game.press_screen = None;
            game.drag_target = None;
        }
    }

    // Live drag feedback: highlight the origin and the intended neighbour.
    if mouse.pressed(MouseButton::Left) {
        if let (Some(start), Some(press), Some(now)) =
            (game.press_cell, game.press_screen, cursor_screen)
        {
            let delta = now - press;
            if delta.length() >= DRAG_THRESHOLD {
                let target = drag_target_for(start, delta, mouse_cell);
                if target != game.drag_target {
                    game.drag_target = target;
                    if target.is_some() && !game.muted {
                        audio::play_sfx(&mut commands, &audio, Sfx::Hover, 0.12, 1.25);
                    }
                }
                if target.is_some() {
                    game.hover = target;
                    game.hint = None;
                }
                game.idle = 0.0;
            } else {
                game.drag_target = None;
            }
        }
    }

    if mouse.just_released(MouseButton::Left) {
        let start = game.press_cell.take();
        let press = game.press_screen.take();
        let stored_target = game.drag_target.take();
        let Some(start) = start else {
            return;
        };

        let delta = cursor_screen.zip(press).map(|(now, pressed)| now - pressed);
        let dragged = delta.map(|d| d.length() >= DRAG_THRESHOLD).unwrap_or(false);
        if dragged && mouse_cell != Some(start) {
            let target = delta
                .and_then(|d| drag_target_for(start, d, mouse_cell))
                .or(stored_target);
            if let Some(target) = target {
                start_swap(&mut game, &mut commands, &art, &audio, start, target);
            }
            game.idle = 0.0;
            return;
        }

        let Some(cell) = mouse_cell else {
            game.selected = None;
            return;
        };
        if start == cell {
            match game.selected {
                Some(sel) if sel == cell => {
                    game.selected = None;
                }
                Some(sel) if sel.is_adjacent(cell) => {
                    start_swap(&mut game, &mut commands, &art, &audio, sel, cell);
                }
                _ => {
                    game.selected = Some(cell);
                    game.idle = 0.0;
                    if !game.muted {
                        audio::play_sfx(&mut commands, &audio, Sfx::Select, 0.35, 1.0);
                    }
                }
            }
        } else if start.is_adjacent(cell) {
            start_swap(&mut game, &mut commands, &art, &audio, start, cell);
        } else if let Some(sel) = game.selected {
            if sel.is_adjacent(cell) {
                start_swap(&mut game, &mut commands, &art, &audio, sel, cell);
            } else {
                game.selected = Some(cell);
            }
        }
    }

    if let Some((a, b)) = game.keyboard_swap.take() {
        start_swap(&mut game, &mut commands, &art, &audio, a, b);
    }
}

fn start_swap(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    audio: &AudioAssets,
    a: Pos,
    b: Pos,
) {
    if game.phase != Phase::Idle || !a.is_adjacent(b) {
        return;
    }
    if game.board.gem(a).is_none() || game.board.gem(b).is_none() {
        return;
    }
    game.hint = None;
    game.selected = None;
    game.press_cell = None;
    game.press_screen = None;
    game.drag_target = None;
    game.idle = 0.0;
    game.moves += 1;
    game.chain_max_cascade = 0;
    game.chain_clears = 0;
    game.chain_clocks = 0;
    game.chain_special = None;
    game.land_sound_played = false;
    game.board.swap(a, b);
    let va = game.views[a.row][a.col];
    let vb = game.views[b.row][b.col];
    game.views[a.row][a.col] = vb;
    game.views[b.row][b.col] = va;
    let ca = cell_center(a);
    let cb = cell_center(b);
    for (entity, from, to) in [(va, ca, cb), (vb, cb, ca)] {
        if let Some(e) = entity {
            commands.entity(e).insert(fx::MoveTween {
                start: from,
                end: to,
                t: 0.0,
                dur: 0.17,
                arc: 14.0,
                spin: 0.22,
            });
            commands.entity(e).remove::<fx::Fall>();
        }
    }
    game.phase = Phase::Swap {
        a,
        b,
        t: 0.0,
        back: false,
    };
    if !game.muted {
        let speed = 1.0 + game.rng.range(-0.03, 0.03);
        audio::play_sfx(commands, audio, Sfx::Swap, 0.34, speed);
    }
    let _ = art;
}

fn handle_ui_actions(
    mut commands: Commands,
    mut game: ResMut<Game>,
    art: Res<Art>,
    audio: Res<AudioAssets>,
    stage: Res<Stage>,
    mut actions: ResMut<UiActions>,
    mut shake: ResMut<Shake>,
) {
    let queued: Vec<Action> = std::mem::take(&mut actions.0);
    for action in queued {
        match action {
            Action::Start(mode) => {
                begin_mode(
                    &mut game,
                    &mut commands,
                    &art,
                    &audio,
                    stage.board_root,
                    mode,
                );
            }
            Action::Resume => {
                if game.screen == Screen::Paused {
                    game.screen = Screen::Playing;
                }
            }
            Action::Pause => {
                if game.screen == Screen::Playing {
                    game.screen = Screen::Paused;
                    game.selected = None;
                    game.hint = None;
                    game.press_cell = None;
                    game.press_screen = None;
                    game.drag_target = None;
                    save_game(&game);
                }
            }
            Action::Restart => {
                if matches!(
                    game.screen,
                    Screen::Paused | Screen::GameOver | Screen::Playing
                ) {
                    save_game(&game);
                    let mode = game.mode;
                    begin_mode(
                        &mut game,
                        &mut commands,
                        &art,
                        &audio,
                        stage.board_root,
                        mode,
                    );
                }
            }
            Action::Menu => {
                despawn_views(&mut game, &mut commands);
                game.screen = Screen::Menu;
                game.phase = Phase::Idle;
                game.selected = None;
                game.hover = None;
                game.press_cell = None;
                game.press_screen = None;
                game.drag_target = None;
                game.hint = None;
                game.banner_timer = 0.0;
                game.toast = None;
                game.cascade = 0;
                shake.clear();
                save_game(&game);
            }
            Action::Hint => {
                if game.screen == Screen::Playing && game.phase == Phase::Idle {
                    show_hint(&mut game, &mut commands, &audio);
                }
            }
            Action::ToggleSound => {
                game.muted = !game.muted;
                if !game.muted {
                    audio::play_sfx(&mut commands, &audio, Sfx::Click, 0.28, 1.15);
                }
                save_game(&game);
            }
            Action::Quit => {
                std::process::exit(0);
            }
        }
    }
}

fn show_hint(game: &mut Game, commands: &mut Commands, audio: &AudioAssets) {
    if let Some((a, b)) = game.board.find_hint() {
        game.hint = Some((a, b));
        game.idle = 0.0;
        if !game.muted {
            audio::play_sfx(commands, audio, Sfx::Hint, 0.4, 1.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_phase(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Game>,
    art: Res<Art>,
    audio: Res<AudioAssets>,
    stage: Res<Stage>,
    mut shake: ResMut<Shake>,
    falls: Query<(), With<fx::Fall>>,
    drops: Query<&fx::SpawnPop>,
) {
    if game.screen != Screen::Playing {
        return;
    }
    let dt = time.delta_secs().min(0.05);

    if game.toast.is_some() {
        let expired = if let Some((_, t)) = game.toast.as_mut() {
            *t -= dt;
            *t <= 0.0
        } else {
            false
        };
        if expired {
            game.toast = None;
        }
    }
    if game.banner_timer > 0.0 {
        game.banner_timer = (game.banner_timer - dt).max(0.0);
    }
    game.voice_cooldown = (game.voice_cooldown - dt).max(0.0);

    let best_index = game.mode.index();
    if game.score > game.best[best_index] {
        game.best[best_index] = game.score;
    }

    if game.mode == Mode::Lightning && !matches!(game.phase, Phase::Intro { .. }) {
        game.time_left -= dt;
        if game.time_left <= 0.0 {
            game.time_left = 0.0;
            game_over(&mut game, &mut commands, &audio, "TIME'S UP");
            return;
        }
        let secs = game.time_left.ceil() as i32;
        if secs != game.last_tick {
            let previous = game.last_tick;
            game.last_tick = secs;
            if secs <= 10 && secs > 0 && !game.muted {
                audio::play_sfx(&mut commands, &audio, Sfx::Tick, 0.30, 1.0);
            }
            if secs == 10 && previous > 10 && !game.muted && game.voice_cooldown <= 0.0 {
                audio::play_voice(&mut commands, &audio, VoiceLine::FinishIt, 0.82);
                game.voice_cooldown = 2.5;
            }
        }
    }

    let phase = game.phase;
    match phase {
        Phase::Intro { t } => {
            let t = t + dt;
            if t >= 1.10 {
                game.phase = Phase::Idle;
                game.idle = 0.0;
                let first_intro = !game.intro_announced;
                if first_intro {
                    game.intro_announced = true;
                    if game.mode == Mode::Lightning && !game.muted {
                        audio::play_voice(&mut commands, &audio, VoiceLine::Fight, 0.82);
                        game.voice_cooldown = 2.0;
                    }
                }
                check_after_settle(
                    &mut game,
                    &mut commands,
                    &art,
                    &audio,
                    stage.board_root,
                    &mut shake,
                );
                if first_intro
                    && game.mode == Mode::Zen
                    && matches!(game.phase, Phase::Idle)
                    && game.toast.is_none()
                {
                    game.toast = Some(("NO MOVES? THE BOARD RESHUFFLES.".to_string(), 3.0));
                }
            } else {
                game.phase = Phase::Intro { t };
            }
        }
        Phase::Idle => {
            game.idle += dt;
            if game.idle > 7.0 && game.hint.is_none() {
                show_hint(&mut game, &mut commands, &audio);
            }
        }
        Phase::Swap { a, b, t, back } => {
            let t = t + dt;
            if t >= 0.17 {
                if back {
                    game.phase = Phase::Idle;
                } else {
                    let hyper = game
                        .board
                        .gem(a)
                        .map(|g| g.special == Special::Hyper)
                        .unwrap_or(false)
                        || game
                            .board
                            .gem(b)
                            .map(|g| g.special == Special::Hyper)
                            .unwrap_or(false);
                    if hyper {
                        if let Some(res) = game.board.hyper_swap(a, b) {
                            game.cascade = 1;
                            apply_resolution(
                                &mut game,
                                &mut commands,
                                &art,
                                &audio,
                                &mut shake,
                                stage.board_root,
                                res,
                            );
                        } else {
                            game.phase = Phase::Idle;
                        }
                    } else if !game.board.find_matches(Some(b)).is_empty() {
                        game.cascade = 1;
                        if let Some(res) = game.board.resolve_matches(Some(b)) {
                            apply_resolution(
                                &mut game,
                                &mut commands,
                                &art,
                                &audio,
                                &mut shake,
                                stage.board_root,
                                res,
                            );
                        }
                    } else {
                        // No match: undo the logical swap and animate the gems home.
                        game.board.swap(a, b);
                        let va = game.views[a.row][a.col];
                        let vb = game.views[b.row][b.col];
                        game.views[a.row][a.col] = vb;
                        game.views[b.row][b.col] = va;
                        let ca = cell_center(a);
                        let cb = cell_center(b);
                        for (entity, from, to) in [(va, ca, cb), (vb, cb, ca)] {
                            if let Some(e) = entity {
                                commands.entity(e).insert(fx::MoveTween {
                                    start: from,
                                    end: to,
                                    t: 0.0,
                                    dur: 0.16,
                                    arc: -8.0,
                                    spin: -0.15,
                                });
                            }
                        }
                        game.selected = None;
                        game.phase = Phase::Swap {
                            a,
                            b,
                            t: 0.0,
                            back: true,
                        };
                        if !game.muted {
                            audio::play_sfx(&mut commands, &audio, Sfx::Invalid, 0.35, 1.0);
                        }
                        shake.add(0.05);
                    }
                }
            } else {
                game.phase = Phase::Swap { a, b, t, back };
            }
        }
        Phase::Clearing { t } => {
            let t = t + dt;
            if t >= 0.46 {
                collapse_board(&mut game, &mut commands, &art, stage.board_root);
                game.phase = Phase::Falling { settle: 0.0 };
            } else {
                game.phase = Phase::Clearing { t };
            }
        }
        Phase::Falling { settle } => {
            let mut settle = settle;
            let still_dropping = drops.iter().any(|p| p.drop > 0.0);
            if falls.is_empty() && !still_dropping {
                settle += dt;
            } else {
                settle = 0.0;
            }
            if settle >= 0.11 {
                if !game.board.find_matches(None).is_empty() {
                    game.cascade += 1;
                    if let Some(res) = game.board.resolve_matches(None) {
                        apply_resolution(
                            &mut game,
                            &mut commands,
                            &art,
                            &audio,
                            &mut shake,
                            stage.board_root,
                            res,
                        );
                    }
                } else {
                    game.cascade = 0;
                    game.phase = Phase::Idle;
                    game.idle = 0.0;
                    game.hint = None;
                    check_after_settle(
                        &mut game,
                        &mut commands,
                        &art,
                        &audio,
                        stage.board_root,
                        &mut shake,
                    );
                }
            } else {
                game.phase = Phase::Falling { settle };
            }
        }
        Phase::LevelUp { t, spawned } => {
            let t = t + dt;
            if !spawned && t >= 1.20 {
                game.board = Board::new_random(&mut game.rng);
                game.views = [[None; N]; N];
                spawn_board(&mut game, &mut commands, &art, stage.board_root, true);
                game.phase = Phase::LevelUp { t, spawned: true };
            } else if t >= 2.55 {
                game.phase = Phase::Idle;
                game.idle = 0.0;
            } else {
                game.phase = Phase::LevelUp { t, spawned };
            }
        }
        Phase::Shuffling { t, spawned } => {
            let t = t + dt;
            if !spawned && t >= 0.40 {
                game.views = [[None; N]; N];
                spawn_board(&mut game, &mut commands, &art, stage.board_root, true);
                game.phase = Phase::Shuffling { t, spawned: true };
            } else if t >= 1.15 {
                game.phase = Phase::Idle;
                game.idle = 0.0;
            } else {
                game.phase = Phase::Shuffling { t, spawned };
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn check_after_settle(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    audio: &AudioAssets,
    board_root: Entity,
    shake: &mut Shake,
) {
    if game.score.saturating_sub(game.level_base) >= game.goal && game.mode == Mode::Classic {
        start_level_up(game, commands, art, audio, shake);
        return;
    }

    if game.board.find_hint().is_none() {
        match game.mode {
            Mode::Classic => {
                game_over(game, commands, audio, "NO MORE MOVES");
            }
            Mode::Lightning | Mode::Zen => {
                start_shuffle(game, commands, art, audio, board_root);
            }
        }
        return;
    }

    maybe_praise(game, commands, audio);
    if game.mode == Mode::Lightning {
        maybe_spawn_time_gem(game, commands, art, audio);
    }
    let _ = board_root;
}

fn start_level_up(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    audio: &AudioAssets,
    shake: &mut Shake,
) {
    game.level += 1;
    let bonus = 400 + game.level as u64 * 200;
    game.score += bonus;
    game.level_base = game.score;
    game.goal = goal_for_level(game.level);
    game.banner_title = format!("LEVEL {}", game.level);
    game.banner_sub = format!("LEVEL BONUS  +{}", format_score(bonus));
    game.banner_timer = 2.8;
    game.banner_total = 2.8;
    game.phase = Phase::LevelUp {
        t: 0.0,
        spawned: false,
    };
    game.selected = None;
    game.hint = None;
    game.hover = None;
    game.press_cell = None;
    game.press_screen = None;
    game.drag_target = None;

    // Open the warp portal.
    commands.spawn((
        Sprite {
            image: art.vortex.clone(),
            custom_size: Some(Vec2::splat(920.0)),
            color: Color::srgba(1.0, 1.0, 1.0, 0.0),
            ..default()
        },
        Transform::from_xyz(BOARD_CENTER.x, BOARD_CENTER.y, 90.0),
        PortalFx {
            t: 0.0,
            dur: 2.35,
            spin: 2.3,
        },
    ));
    fx::spawn_ring(
        commands,
        art,
        BOARD_CENTER,
        Color::srgba(0.55, 0.86, 1.0, 0.8),
        0.2,
        3.8,
    );

    for p in Board::all_positions() {
        if let Some(e) = game.views[p.row][p.col].take() {
            let start = cell_center(p);
            let distance = start.distance(BOARD_CENTER);
            let norm = (distance / 520.0).clamp(0.0, 1.0);
            commands.entity(e).insert(SuckIn {
                start,
                center: BOARD_CENTER,
                t: 0.0,
                delay: (1.0 - norm) * 0.08,
                dur: 0.55 + norm * 0.20,
                spin: 4.8,
            });
        }
    }
    game.views = [[None; N]; N];
    fx::spawn_screen_flash(commands, art, Color::srgba(1.0, 0.80, 0.38, 0.18), 0.5);
    shake.add(0.24);
    if !game.muted {
        audio::play_sfx(commands, audio, Sfx::Shuffle, 0.48, 0.78);
    }
    if !game.muted {
        audio::play_sfx(commands, audio, Sfx::LevelUp, 0.7, 1.0);
        audio::play_voice(commands, audio, VoiceLine::LevelComplete, 0.80);
    }
    game.voice_cooldown = 2.5;
    game.chain_max_cascade = 0;
    game.chain_clears = 0;
    game.chain_clocks = 0;
    game.chain_special = None;
}

fn start_shuffle(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    audio: &AudioAssets,
    board_root: Entity,
) {
    let mut shuffled = game.board.shuffle(&mut game.rng);
    if !shuffled {
        game.board = Board::new_random(&mut game.rng);
        shuffled = true;
    }
    let _ = shuffled;
    for p in Board::all_positions() {
        if let Some(e) = game.views[p.row][p.col].take() {
            commands.entity(e).insert(fx::Vanish {
                t: 0.0,
                delay: game.rng.range(0.0, 0.12),
                base_color: Color::WHITE,
            });
        }
    }
    game.views = [[None; N]; N];
    game.phase = Phase::Shuffling {
        t: 0.0,
        spawned: false,
    };
    game.selected = None;
    game.hint = None;
    game.chain_max_cascade = 0;
    game.chain_clears = 0;
    game.chain_clocks = 0;
    game.chain_special = None;
    game.toast = Some(("THE BOARD IS SHUFFLING".to_string(), 2.0));
    if !game.muted {
        audio::play_sfx(commands, audio, Sfx::Shuffle, 0.5, 1.0);
    }
    let _ = (art, board_root);
}

fn maybe_spawn_time_gem(game: &mut Game, commands: &mut Commands, art: &Art, audio: &AudioAssets) {
    let clocks = Board::all_positions()
        .filter(|p| game.board.gem(*p).map(|g| g.special) == Some(Special::Clock))
        .count();
    if clocks >= 2 {
        return;
    }
    game.clock_charge += 2;
    let threshold = 12 + clocks as u32 * 8;
    if game.clock_charge < threshold {
        return;
    }
    game.clock_charge = 0;
    let candidates: Vec<Pos> = Board::all_positions()
        .filter(|p| {
            game.board
                .gem(*p)
                .map(|g| g.special == Special::None)
                .unwrap_or(false)
        })
        .collect();
    if candidates.is_empty() {
        return;
    }
    let p = candidates[game.rng.below(candidates.len())];
    if let Some(mut gem) = game.board.gem(p) {
        gem.special = Special::Clock;
        game.board.set(p, Some(gem));
        if let Some(e) = game.views[p.row][p.col] {
            attach_special_overlay(commands, art, e, Special::Clock);
        }
        fx::spawn_soft_sparkles(
            commands,
            art,
            cell_center(p),
            color_cyan(),
            10,
            &mut game.rng,
        );
        fx::spawn_ring(commands, art, cell_center(p), color_cyan(), 0.2, 1.4);
        game.toast = Some(("TIME GEM APPEARED".to_string(), 2.0));
        if !game.muted {
            audio::play_sfx(commands, audio, Sfx::Clock, 0.42, 1.2);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_resolution(
    game: &mut Game,
    commands: &mut Commands,
    art: &Art,
    audio: &AudioAssets,
    shake: &mut Shake,
    board_root: Entity,
    res: Resolution,
) {
    let mult = game.cascade.max(1).min(8) as u64;
    let mut pts = res.cleared.len() as u64 * 12 * mult;
    for g in &res.groups {
        pts += match g.cells.len() {
            3 => 20,
            4 => 55,
            5 => 120,
            n => 120 + (n.saturating_sub(5) as u64) * 30,
        };
        pts += match g.special {
            Special::Flame => 60,
            Special::Star => 150,
            Special::Hyper => 400,
            _ => 0,
        };
    }
    if res.groups.is_empty() {
        pts += res.cleared.len() as u64 * 16;
    }
    pts += res.fired.len() as u64 * 45;

    game.score += pts;
    game.gems_cleared += res.cleared.len() as u64;
    game.best_cascade = game.best_cascade.max(game.cascade);
    game.clock_charge += res.cleared.len() as u32;
    game.chain_max_cascade = game.chain_max_cascade.max(game.cascade);
    game.chain_clears += res.cleared.len() as u32;
    game.chain_clocks += res.clocks_cleared;
    for (_, gem) in &res.created {
        if special_rank(gem.special) > game.chain_special.map(special_rank).unwrap_or(0) {
            game.chain_special = Some(gem.special);
        }
    }

    // Time rewards in Lightning mode.
    if game.mode == Mode::Lightning {
        if res.clocks_cleared > 0 {
            let add = 6.0 * res.clocks_cleared as f32;
            game.time_left = (game.time_left + add).min(99.0);
            game.toast = Some((format!("TIME GEM  +{} SECONDS", add as i32), 2.2));
            if !game.muted {
                audio::play_sfx(commands, audio, Sfx::Clock, 0.55, 1.0);
            }
        }
        if game.cascade > 1 {
            game.time_left = (game.time_left + 0.5 * (game.cascade - 1) as f32).min(99.0);
        }
    }

    // Remove cleared pieces and paint their exit.
    let big_clear = res.cleared.len() > 18;
    for (i, (p, gem)) in res.cleared_gems.iter().enumerate() {
        let pos = cell_center(*p);
        let color = gem_particle_color(gem.color);
        if let Some(e) = game.views[p.row][p.col].take() {
            commands.entity(e).insert(fx::Vanish {
                t: 0.0,
                delay: (i % 9) as f32 * 0.015,
                base_color: Color::WHITE,
            });
        }
        let count = if big_clear { 1 } else { 3 };
        fx::spawn_burst(commands, art, pos, color, count, 210.0, &mut game.rng);
        if gem.special != Special::None {
            fx::spawn_ring(commands, art, pos, color, 0.2, 1.5);
        }
    }

    // Place newly created power gems.
    for (p, gem) in &res.created {
        if let Some(old) = game.views[p.row][p.col].take() {
            commands.entity(old).despawn_recursive();
        }
        let e = spawn_gem(commands, art, board_root, *p, *gem, Some(0.0), true);
        game.views[p.row][p.col] = Some(e);
        let color = gem_particle_color(gem.color);
        fx::spawn_ring(commands, art, cell_center(*p), color, 0.2, 1.8);
        fx::spawn_soft_sparkles(commands, art, cell_center(*p), color, 12, &mut game.rng);
        if !game.muted {
            let sfx = match gem.special {
                Special::Hyper => Sfx::Hyper,
                Special::Star => Sfx::Star,
                Special::Flame => Sfx::Flame,
                _ => Sfx::Cascade,
            };
            audio::play_sfx(commands, audio, sfx, 0.25, 1.22);
        }
    }

    // Power-gem detonations and their punctuation.
    let mut flame = false;
    let mut star = false;
    let mut hyper = false;
    for (p, kind) in &res.fired {
        let color = match kind {
            Special::Flame => Color::srgb(1.0, 0.45, 0.10),
            Special::Star => color_gold(),
            Special::Hyper => color_cyan(),
            _ => color_cream(),
        };
        fx::spawn_ring(commands, art, cell_center(*p), color, 0.15, 3.0);
        fx::spawn_burst(
            commands,
            art,
            cell_center(*p),
            color,
            12,
            420.0,
            &mut game.rng,
        );
        match kind {
            Special::Flame => flame = true,
            Special::Star => star = true,
            Special::Hyper => hyper = true,
            _ => {}
        }
    }
    if flame || star || hyper {
        let amount = if hyper {
            0.48
        } else if star {
            0.28
        } else {
            0.20
        };
        shake.add(amount);
    }
    if flame && !game.muted {
        audio::play_sfx(commands, audio, Sfx::Flame, 0.62, 1.0);
    }
    if star && !game.muted {
        audio::play_sfx(commands, audio, Sfx::Star, 0.5, 1.05);
    }
    if hyper && !game.muted {
        audio::play_sfx(commands, audio, Sfx::Hyper, 0.65, 0.95);
        fx::spawn_screen_flash(commands, art, Color::srgba(0.72, 0.88, 1.0, 0.16), 0.35);
    }

    // Match chime, pitched by cascade depth.
    if !game.muted {
        if let Some(group) = res.groups.first() {
            let sfx = match group.color.index() {
                0 => Sfx::Match0,
                1 => Sfx::Match1,
                2 => Sfx::Match2,
                3 => Sfx::Match3,
                4 => Sfx::Match4,
                5 => Sfx::Match5,
                _ => Sfx::Match6,
            };
            let speed = 1.0 + (game.cascade.saturating_sub(1) as f32 * 0.045).min(0.32);
            audio::play_sfx(commands, audio, sfx, 0.34, speed);
        }
        if game.cascade > 1 {
            audio::play_sfx(
                commands,
                audio,
                Sfx::Cascade,
                0.18,
                1.0 + (game.cascade as f32 * 0.03),
            );
        }
    }

    // Floating score and combo shout.
    let mut center = Vec2::ZERO;
    let mut n = 0.0;
    for (p, _) in &res.cleared_gems {
        center += cell_center(*p);
        n += 1.0;
    }
    for (p, _) in &res.created {
        center += cell_center(*p);
        n += 1.0;
    }
    if n > 0.0 {
        center /= n;
        let color = if game.cascade > 2 {
            color_gold()
        } else {
            color_cream()
        };
        fx::spawn_float_text(
            commands,
            art,
            format!("+{}", format_score(pts)),
            center + Vec2::new(0.0, 26.0),
            color,
            30.0,
            false,
        );
    }
    if game.cascade >= 3 {
        fx::spawn_float_text(
            commands,
            art,
            format!("CASCADE x{}", game.cascade),
            BOARD_CENTER + Vec2::new(0.0, 150.0),
            color_gold(),
            46.0,
            true,
        );
    }
    shake.add(if res.cleared.len() > 8 { 0.09 } else { 0.035 });

    game.phase = Phase::Clearing { t: 0.0 };
}

fn collapse_board(game: &mut Game, commands: &mut Commands, art: &Art, board_root: Entity) {
    let moves = game.board.collapse(&mut game.rng);
    let mut new_count = 0usize;
    for m in moves {
        if m.is_new {
            let Some(gem) = game.board.gem(m.to) else {
                continue;
            };
            let delay = new_count as f32 * 0.025 + game.rng.range(0.0, 0.05);
            let e = spawn_gem(commands, art, board_root, m.to, gem, Some(delay), false);
            commands.entity(e).insert(fx::SpawnPop {
                t: 0.0,
                delay,
                overshoot: false,
                base_y: cell_center(m.to).y,
                drop: 76.0,
            });
            game.views[m.to.row][m.to.col] = Some(e);
            new_count += 1;
            if game.rng.chance(0.35) {
                fx::spawn_soft_sparkles(
                    commands,
                    art,
                    cell_center(m.to),
                    gem_particle_color(gem.color),
                    2,
                    &mut game.rng,
                );
            }
        } else if m.from_row >= 0 {
            let from = Pos::new(m.from_row as usize, m.to.col);
            if let Some(e) = game.views[from.row][from.col].take() {
                game.views[m.to.row][m.to.col] = Some(e);
                commands.entity(e).insert(fx::Fall {
                    target_y: cell_center(m.to).y,
                    vy: 0.0,
                    delay: 0.0,
                });
            } else if let Some(gem) = game.board.gem(m.to) {
                let e = spawn_gem(commands, art, board_root, m.to, gem, Some(0.0), true);
                game.views[m.to.row][m.to.col] = Some(e);
            }
        }
    }
}

fn update_shown_score(time: Res<Time>, mut game: ResMut<Game>) {
    let target = game.score as f32;
    let diff = target - game.shown_score;
    if diff.abs() < 0.6 {
        game.shown_score = target;
    } else {
        let speed = 11.0;
        game.shown_score += diff * (1.0 - (-speed * time.delta_secs()).exp());
    }
}

fn animate_flame_rings(
    time: Res<Time>,
    art: Res<Art>,
    mut rings: Query<(&mut FlameRing, &mut Sprite, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (mut ring, mut sprite, mut tf) in &mut rings {
        let frames = &art.flame_rings[ring.color];
        if frames.is_empty() {
            continue;
        }
        let frame = ((t * ring.fps) as usize + ring.offset) % frames.len();
        if frame != ring.frame {
            sprite.image = frames[frame].clone();
            ring.frame = frame;
        }
        let flicker = 0.88 + 0.12 * (t * 18.0 + ring.offset as f32 * 1.7).sin();
        sprite.color = Color::srgba(1.0, 1.0, 1.0, (ring.alpha * flicker).clamp(0.0, 1.0));
        let s = 1.0 + (t * 9.0 + ring.offset as f32).sin() * 0.015;
        tf.scale = Vec3::new(s, s, 1.0);
    }
}

fn play_gem_landings(
    mut commands: Commands,
    audio: Res<AudioAssets>,
    mut game: ResMut<Game>,
    mut landed: Query<(Entity, &fx::Landed)>,
    mut sequence: Local<u32>,
) {
    let count = landed.iter().count();
    if count == 0 {
        return;
    }
    let strength = landed
        .iter()
        .map(|(_, marker)| marker.strength)
        .fold(0.0f32, f32::max);
    for (e, _) in &mut landed {
        commands.entity(e).remove::<fx::Landed>();
    }
    if game.screen != Screen::Playing || game.muted || game.land_sound_played {
        return;
    }

    let variant = (*sequence % 3) as usize;
    let sfx = [Sfx::Land0, Sfx::Land1, Sfx::Land2][variant];
    let speed = 0.97 + ((*sequence * 7) % 7) as f32 * 0.009;
    let volume = 0.34 + strength * 0.08;
    audio::play_sfx(&mut commands, &audio, sfx, volume, speed);
    // One two-tap glass tink per player move, no matter how many jewels refill
    // or how many cascade waves follow.
    game.land_sound_played = true;
    *sequence = sequence.wrapping_add(1);
}

fn update_portal_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut portals: Query<(Entity, &mut PortalFx, &mut Sprite, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut portal, mut sprite, mut tf) in &mut portals {
        portal.t += dt;
        let t = portal.t;
        let open = smoothstep01((t / 0.30).clamp(0.0, 1.0));
        let close = 1.0 - smoothstep01(((t - 1.50) / 0.85).clamp(0.0, 1.0));
        let breath = 1.0 + 0.035 * (t * 9.0).sin();
        let s = open * breath * (1.0 + 0.10 * (1.0 - close));
        tf.scale = Vec3::new(s, s, 1.0);
        tf.rotation *= Quat::from_rotation_z(portal.spin * dt);
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.96 * open * close);
        if t >= portal.dur {
            commands.entity(e).despawn();
        }
    }
}

fn update_suck_ins(
    mut commands: Commands,
    time: Res<Time>,
    mut gems: Query<(Entity, &mut SuckIn, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut suck, mut tf, mut sprite) in &mut gems {
        suck.t += dt;
        if suck.t < suck.delay {
            continue;
        }
        let u = ((suck.t - suck.delay) / suck.dur).clamp(0.0, 1.0);
        let dx = suck.start.x - suck.center.x;
        let dy = suck.start.y - suck.center.y;
        let radius = (dx * dx + dy * dy).sqrt() * (1.0 - u).powf(1.6);
        let angle = dy.atan2(dx) + suck.spin * u.powf(1.7);
        tf.translation.x = suck.center.x + angle.cos() * radius;
        tf.translation.y = suck.center.y + angle.sin() * radius;
        let s = (1.0 - u).powf(0.72);
        tf.scale = Vec3::new(s, s, 1.0);
        tf.rotation = Quat::from_rotation_z(suck.spin * u * 0.8);
        let alpha = 1.0 - smoothstep01(((u - 0.72) / 0.28).clamp(0.0, 1.0));
        sprite.color = Color::srgba(1.0, 1.0, 1.0, alpha);
        if u >= 1.0 {
            commands.entity(e).despawn_recursive();
        }
    }
}

fn update_board_visuals(
    time: Res<Time>,
    game: Res<Game>,
    mut selection: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SelectionAura>,
            Without<HoverMarker>,
            Without<HintMarker>,
            Without<DragAura>,
        ),
    >,
    mut drag_aura: Query<
        (&mut Transform, &mut Visibility),
        (
            With<DragAura>,
            Without<SelectionAura>,
            Without<HoverMarker>,
            Without<HintMarker>,
        ),
    >,
    mut hover: Query<
        (&mut Transform, &mut Visibility, &mut Sprite),
        (
            With<HoverMarker>,
            Without<SelectionAura>,
            Without<HintMarker>,
            Without<DragAura>,
        ),
    >,
    mut hints: Query<
        (&HintMarker, &mut Transform, &mut Visibility, &mut Sprite),
        (
            Without<SelectionAura>,
            Without<HoverMarker>,
            Without<DragAura>,
        ),
    >,
) {
    let t = time.elapsed_secs();
    let playing = game.screen == Screen::Playing;
    let idle = game.phase == Phase::Idle;
    let drag_origin = game
        .press_cell
        .filter(|_| game.drag_target.is_some() && playing && idle);
    let dragging = drag_origin.is_some();

    if let Ok((mut tf, mut vis)) = selection.get_single_mut() {
        let visible = playing && idle && game.selected.is_some() && !dragging;
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some(sel) = game.selected {
            let p = cell_center(sel);
            tf.translation.x = p.x;
            tf.translation.y = p.y;
            let s = 1.0 + (t * 3.0).sin() * 0.025;
            tf.scale = Vec3::new(s, s, 1.0);
            tf.rotation = Quat::from_rotation_z(t * 0.25);
        }
    }

    if let Ok((mut tf, mut vis)) = drag_aura.get_single_mut() {
        *vis = if dragging {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some(origin) = drag_origin {
            let p = cell_center(origin);
            tf.translation.x = p.x;
            tf.translation.y = p.y;
            let s = 1.02 + (t * 4.2).sin() * 0.03;
            tf.scale = Vec3::new(s, s, 1.0);
            tf.rotation = Quat::from_rotation_z(-t * 0.35);
        }
    }

    if let Ok((mut tf, mut vis, mut sprite)) = hover.get_single_mut() {
        let visible =
            playing && idle && game.hover.is_some() && (dragging || game.hover != game.selected);
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some(cell) = game.hover {
            let p = cell_center(cell);
            tf.translation.x = p.x;
            tf.translation.y = p.y;
            let pulse = 0.5 + 0.5 * (t * 2.4).sin();
            let s = 1.0 + pulse * 0.035;
            tf.scale = Vec3::new(s, s, 1.0);
            sprite.color = if dragging {
                Color::srgba(1.0, 0.80, 0.34, 0.26 + pulse * 0.14)
            } else {
                Color::srgba(0.55, 0.85, 1.0, 0.12 + pulse * 0.06)
            };
        }
    }

    for (marker, mut tf, mut vis, mut sprite) in &mut hints {
        let visible = playing && idle && game.hint.is_some();
        *vis = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some((a, b)) = game.hint {
            let p = cell_center(if marker.0 == 0 { a } else { b });
            tf.translation.x = p.x;
            tf.translation.y = p.y;
            let pulse = 0.5 + 0.5 * (t * 3.2 + marker.0 as f32 * 1.6).sin();
            let s = 1.0 + pulse * 0.08;
            tf.scale = Vec3::new(s, s, 1.0);
            tf.rotation = Quat::from_rotation_z(t * 0.4 + marker.0 as f32);
            sprite.color = Color::srgba(0.55, 0.9, 1.0, 0.45 + pulse * 0.3);
        }
    }
}

fn sync_board_visibility(game: Res<Game>, stage: Res<Stage>, mut q: Query<&mut Visibility>) {
    if let Ok(mut vis) = q.get_mut(stage.board_root) {
        *vis = if game.screen.shows_board() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

fn cleanup_menu_fx(
    mut commands: Commands,
    game: Res<Game>,
    fx: Query<Entity, With<fx::GameplayFx>>,
) {
    if game.screen == Screen::Menu {
        for e in &fx {
            commands.entity(e).despawn();
        }
    }
}

fn demo_driver(
    time: Res<Time>,
    mut commands: Commands,
    mut game: ResMut<Game>,
    art: Res<Art>,
    audio: Res<AudioAssets>,
) {
    if !game.demo || game.screen != Screen::Playing {
        return;
    }
    if game.phase != Phase::Idle {
        return;
    }
    game.demo_timer -= time.delta_secs();
    if game.demo_timer > 0.0 {
        return;
    }
    game.demo_timer = 0.85;
    if let Some((a, b)) = game.board.find_hint() {
        start_swap(&mut game, &mut commands, &art, &audio, a, b);
    }
}

fn game_over(game: &mut Game, commands: &mut Commands, audio: &AudioAssets, reason: &str) {
    game.over_reason = reason.to_string();
    game.screen = Screen::GameOver;
    game.selected = None;
    game.hint = None;
    game.hover = None;
    game.new_best = game.score > game.record_at_start && game.score > 0;
    let best_index = game.mode.index();
    if game.score > game.best[best_index] {
        game.best[best_index] = game.score;
    }
    game.voice_cooldown = 3.0;
    game.chain_max_cascade = 0;
    game.chain_clears = 0;
    game.chain_clocks = 0;
    game.chain_special = None;
    save_game(game);
    if !game.muted {
        audio::play_sfx(commands, audio, Sfx::GameOver, 0.7, 1.0);
        audio::play_voice(commands, audio, VoiceLine::GameOver, 0.82);
    }
}

fn sync_music(
    mut commands: Commands,
    audio: Res<AudioAssets>,
    game: Res<Game>,
    mut state: ResMut<MusicState>,
) {
    let desired = match game.screen {
        Screen::Menu => Some(Track::Menu),
        Screen::Playing | Screen::Paused => Some(Track::Game),
        Screen::GameOver => None,
    };
    if desired != state.track {
        if let Some(old) = state.entity.take() {
            commands.entity(old).insert(MusicFade {
                to: 0.0,
                t: 0.0,
                dur: 0.9,
                despawn: true,
            });
        }
        state.track = desired;
        if let Some(track) = desired {
            let handle = match track {
                Track::Menu => audio.menu_music.clone(),
                Track::Game => audio.game_music.clone(),
            };
            let target = match track {
                Track::Menu => 0.34,
                Track::Game => 0.30,
            };
            let entity = commands
                .spawn((
                    AudioPlayer::new(handle),
                    PlaybackSettings::LOOP.with_volume(Volume::new(0.0)),
                    MusicTag,
                    MusicFade {
                        to: target,
                        t: 0.0,
                        dur: 1.6,
                        despawn: false,
                    },
                ))
                .id();
            state.entity = Some(entity);
        }
    }
}

fn update_music(
    mut commands: Commands,
    time: Res<Time>,
    game: Res<Game>,
    state: Res<MusicState>,
    voices: Query<(), (With<audio::AnnouncerVoice>, With<AudioSink>)>,
    mut sinks: Query<(Entity, &AudioSink, &mut MusicFade)>,
) {
    let dt = time.delta_secs().min(0.05);
    let duck = if voices.is_empty() { 1.0 } else { 0.42 };
    for (e, sink, mut fade) in &mut sinks {
        fade.t += dt;
        let u = (fade.t / fade.dur).clamp(0.0, 1.0);
        let v = fade.to * smoothstep01(u) * if game.muted { 0.0 } else { 1.0 } * duck;
        sink.set_volume(v);
        if state.entity == Some(e) {
            if game.screen == Screen::Paused {
                sink.pause();
            } else {
                sink.play();
            }
        }
        if fade.despawn && u >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

fn update_cursor(
    mut commands: Commands,
    windows: Query<Entity, With<PrimaryWindow>>,
    game: Res<Game>,
    pointer: Res<UiPointer>,
    mut last: Local<Option<bool>>,
) {
    let over_interactive = pointer.hovered.is_some()
        || (game.screen == Screen::Playing && game.phase == Phase::Idle && game.hover.is_some());
    if *last != Some(over_interactive) {
        if let Ok(window) = windows.get_single() {
            commands
                .entity(window)
                .insert(CursorIcon::System(if over_interactive {
                    SystemCursorIcon::Pointer
                } else {
                    SystemCursorIcon::Default
                }));
        }
        *last = Some(over_interactive);
    }
}

fn resize_camera(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut camera: Query<&mut OrthographicProjection, With<Camera2d>>,
) {
    let Ok(window) = windows.get_single() else {
        return;
    };
    let w = window.width();
    let h = window.height();
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    // Cover the 1600x1000 design space. Larger windows zoom in so the game keeps
    // the same apparent size; smaller windows zoom out to keep everything visible.
    let scale = (WINDOW_W / w).max(WINDOW_H / h).max(0.25);
    if let Ok(mut projection) = camera.get_single_mut() {
        projection.scale = scale;
    }
}

fn update_dust(time: Res<Time>, mut q: Query<(&Dust, &mut Transform, &mut Sprite)>) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    for (d, mut tf, mut sprite) in &mut q {
        tf.translation.x += d.vel.x * dt;
        tf.translation.y += d.vel.y * dt;
        if tf.translation.x < -1100.0 {
            tf.translation.x = 1100.0;
        }
        if tf.translation.x > 1100.0 {
            tf.translation.x = -1100.0;
        }
        if tf.translation.y > 700.0 {
            tf.translation.y = -700.0;
        }
        if tf.translation.y < -700.0 {
            tf.translation.y = 700.0;
        }
        let a = d.alpha * (0.55 + 0.45 * (t * d.twinkle + d.phase).sin());
        sprite.color = Color::srgba(d.base[0], d.base[1], d.base[2], a.max(0.0));
    }
}

fn gem_particle_color(color: GemColor) -> Color {
    let p = &GEM_PALETTES[color.index()];
    Color::srgb(p.glow[0], p.glow[1], p.glow[2])
}

// --- persistence -----------------------------------------------------------

fn save_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let dir = home
        .join("Library")
        .join("Application Support")
        .join("BejeweledRust");
    let _ = fs::create_dir_all(&dir);
    Some(dir.join("save.txt"))
}

fn load_save() -> Save {
    let mut save = Save {
        best: [0; 3],
        muted: false,
    };
    let Some(path) = save_path() else { return save };
    let Ok(data) = fs::read_to_string(&path) else {
        return save;
    };
    for line in data.lines() {
        if let Some((key, value)) = line.split_once('=') {
            match key.trim() {
                "best_classic" => save.best[0] = value.trim().parse().unwrap_or(0),
                "best_lightning" => save.best[1] = value.trim().parse().unwrap_or(0),
                "best_zen" => save.best[2] = value.trim().parse().unwrap_or(0),
                "muted" => save.muted = value.trim() == "1",
                _ => {}
            }
        }
    }
    save
}

fn save_game(game: &Game) {
    let Some(path) = save_path() else { return };
    let data = format!(
        "best_classic={}\nbest_lightning={}\nbest_zen={}\nmuted={}\n",
        game.best[0],
        game.best[1],
        game.best[2],
        if game.muted { 1 } else { 0 }
    );
    let _ = fs::write(path, data);
}

#[cfg(test)]
mod input_tests {
    use super::*;

    #[test]
    fn drag_target_responds_to_screen_direction() {
        let start = Pos::new(3, 3);
        assert_eq!(
            drag_target_for(start, Vec2::new(30.0, 0.0), None),
            Some(Pos::new(3, 4))
        );
        assert_eq!(
            drag_target_for(start, Vec2::new(-30.0, 0.0), None),
            Some(Pos::new(3, 2))
        );
        assert_eq!(
            drag_target_for(start, Vec2::new(0.0, 30.0), None),
            Some(Pos::new(4, 3))
        );
        assert_eq!(
            drag_target_for(start, Vec2::new(0.0, -30.0), None),
            Some(Pos::new(2, 3))
        );
        assert_eq!(
            drag_target_for(start, Vec2::new(30.0, 5.0), Some(Pos::new(2, 3))),
            Some(Pos::new(2, 3))
        );
        assert_eq!(
            drag_target_for(start, Vec2::new(30.0, 0.0), Some(start)),
            None
        );
        assert_eq!(
            drag_target_for(Pos::new(0, 0), Vec2::new(0.0, -30.0), None),
            None
        );
    }
}
