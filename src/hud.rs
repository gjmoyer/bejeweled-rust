//! World-space interface: title screen, HUD, pause and game-over dialogs.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use bevy::window::PrimaryWindow;

use crate::app::Game;
use crate::art::Art;
use crate::audio::{self, AudioAssets};
use crate::model::*;

#[derive(Resource, Clone, Copy)]
pub struct UiRoots {
    pub menu: Entity,
    pub hud: Entity,
    pub pause: Entity,
    pub gameover: Entity,
    pub banner: Entity,
    pub toast: Entity,
}

#[derive(Resource, Default)]
pub struct UiActions(pub Vec<Action>);

#[derive(Resource, Default)]
pub struct UiPointer {
    pub hovered: Option<Entity>,
    pub pressed: Option<Entity>,
    pub last_hovered: Option<Entity>,
}

#[derive(Component)]
pub struct Clickable {
    pub action: Action,
    pub size: Vec2,
    pub screen: Screen,
}

#[derive(Component, Default)]
pub struct ButtonAnim {
    pub hover: f32,
}

#[derive(Component)]
pub struct UiLabel(pub Label);

#[derive(Clone, Copy)]
pub enum Label {
    Score,
    Best,
    Level,
    LevelCaption,
    Goal,
    ModeName,
    SoundState,
    MenuBest(Mode),
    PauseScore,
    PauseMode,
    GameOverMode,
    GameOverScore,
    GameOverBest,
    GameOverStats,
    NewBest,
    BannerTitle,
    BannerSub,
    ToastText,
}

#[derive(Component)]
pub struct BarFill;

#[derive(Component)]
pub struct BarTrim {
    alpha: f32,
}

#[derive(Component)]
pub struct HudGlow;

#[derive(Component)]
pub struct BannerGlow;

/// HUD pieces that only exist in Zen mode.
#[derive(Component)]
pub struct ZenOnly;

#[derive(Component)]
pub struct EndlessBand;

#[derive(Component)]
pub struct EndlessShimmer;

#[derive(Component)]
pub struct BannerRoot;

#[derive(Component)]
pub struct ToastRoot;

#[derive(Component)]
pub struct DangerOverlay;

#[derive(Clone, Copy)]
enum FontKind {
    Title,
    Ui,
    Bold,
}

fn font(art: &Art, kind: FontKind) -> Handle<Font> {
    match kind {
        FontKind::Title => art.font_title.clone(),
        FontKind::Ui => art.font_ui.clone(),
        FontKind::Bold => art.font_bold.clone(),
    }
}

fn make_root(commands: &mut Commands, pos: Vec2, name: &'static str) -> Entity {
    commands
        .spawn((
            Name::new(name),
            Transform::from_xyz(pos.x, pos.y, 0.0),
            GlobalTransform::default(),
            Visibility::Hidden,
        ))
        .id()
}

fn add_sprite(
    commands: &mut Commands,
    parent: Entity,
    image: Handle<Image>,
    pos: Vec2,
    size: Option<Vec2>,
    z: f32,
    color: Color,
) -> Entity {
    let id = commands
        .spawn((
            Sprite {
                image,
                custom_size: size,
                color,
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, z),
        ))
        .id();
    commands.entity(id).set_parent(parent);
    id
}

#[allow(clippy::too_many_arguments)]
fn add_text(
    commands: &mut Commands,
    parent: Entity,
    art: &Art,
    content: impl Into<String>,
    size: f32,
    color: Color,
    kind: FontKind,
    pos: Vec2,
    z: f32,
    anchor: Anchor,
    label: Option<Label>,
) -> Entity {
    let mut e = commands.spawn((
        Text2d::new(content),
        TextFont {
            font: font(art, kind),
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextLayout::new_with_justify(JustifyText::Center),
        anchor,
        Transform::from_xyz(pos.x, pos.y, z),
    ));
    if let Some(label) = label {
        e.insert(UiLabel(label));
    }
    let id = e.id();
    commands.entity(id).set_parent(parent);
    id
}

#[allow(clippy::too_many_arguments)]
fn add_title_text(
    commands: &mut Commands,
    parent: Entity,
    art: &Art,
    content: impl Into<String>,
    size: f32,
    color: Color,
    pos: Vec2,
    z: f32,
) {
    let content = content.into();
    add_text(
        commands,
        parent,
        art,
        content.clone(),
        size,
        Color::srgba(0.01, 0.01, 0.025, 0.85),
        FontKind::Title,
        pos + Vec2::new(3.0, -5.0),
        z - 0.01,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        parent,
        art,
        content,
        size,
        color,
        FontKind::Title,
        pos,
        z,
        Anchor::Center,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn add_button_inner(
    commands: &mut Commands,
    parent: Entity,
    art: &Art,
    center: Vec2,
    size: Vec2,
    text: impl Into<String>,
    action: Action,
    screen: Screen,
    font_size: f32,
    label: Option<Label>,
    z: f32,
    primary: bool,
) -> Entity {
    let root = commands
        .spawn((
            Sprite {
                image: if primary {
                    art.button_primary.clone()
                } else {
                    art.button.clone()
                },
                custom_size: Some(size),
                color: Color::WHITE,
                ..default()
            },
            Transform::from_xyz(center.x, center.y, z),
            Clickable {
                action,
                size,
                screen,
            },
            ButtonAnim::default(),
        ))
        .id();
    commands.entity(root).set_parent(parent);
    add_text(
        commands,
        root,
        art,
        text,
        font_size,
        if primary {
            Color::srgb(0.09, 0.065, 0.025)
        } else {
            color_cream()
        },
        FontKind::Bold,
        Vec2::new(0.0, 1.0),
        0.1,
        Anchor::Center,
        label,
    );
    root
}

#[allow(clippy::too_many_arguments)]
fn add_button(
    commands: &mut Commands,
    parent: Entity,
    art: &Art,
    center: Vec2,
    size: Vec2,
    text: impl Into<String>,
    action: Action,
    screen: Screen,
    font_size: f32,
    label: Option<Label>,
    z: f32,
) -> Entity {
    add_button_inner(
        commands, parent, art, center, size, text, action, screen, font_size, label, z, false,
    )
}

#[allow(clippy::too_many_arguments)]
fn add_primary_button(
    commands: &mut Commands,
    parent: Entity,
    art: &Art,
    center: Vec2,
    size: Vec2,
    text: impl Into<String>,
    action: Action,
    screen: Screen,
    font_size: f32,
    z: f32,
) -> Entity {
    add_button_inner(
        commands, parent, art, center, size, text, action, screen, font_size, None, z, true,
    )
}

fn gold_line(
    commands: &mut Commands,
    parent: Entity,
    art: &Art,
    pos: Vec2,
    size: Vec2,
    alpha: f32,
) {
    add_sprite(
        commands,
        parent,
        art.white.clone(),
        pos,
        Some(size),
        1.0,
        Color::srgba(0.96, 0.80, 0.45, alpha),
    );
}

pub fn build_ui(commands: &mut Commands, art: &Art) -> UiRoots {
    let menu = make_root(commands, Vec2::ZERO, "MenuRoot");
    let hud = make_root(commands, HUD_CENTER, "HudRoot");
    let pause = make_root(commands, Vec2::ZERO, "PauseRoot");
    let gameover = make_root(commands, Vec2::ZERO, "GameOverRoot");
    let banner = make_root(commands, Vec2::new(BOARD_CENTER.x, -10.0), "BannerRoot");
    let toast = make_root(commands, Vec2::new(BOARD_CENTER.x, 448.0), "ToastRoot");
    commands
        .entity(banner)
        .insert(Transform::from_xyz(BOARD_CENTER.x, -10.0, 300.0));
    commands
        .entity(toast)
        .insert(Transform::from_xyz(BOARD_CENTER.x, 448.0, 320.0));

    build_menu(commands, menu, art);
    build_hud(commands, hud, art);
    build_pause(commands, pause, art);
    build_gameover(commands, gameover, art);
    build_banner(commands, banner, art);
    build_toast(commands, toast, art);

    // Red danger edge, just above the board but below the HUD.
    commands.spawn((
        Sprite {
            image: art.white.clone(),
            custom_size: Some(Vec2::new(2200.0, 1400.0)),
            color: Color::srgba(1.0, 0.12, 0.1, 0.0),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 180.0),
        DangerOverlay,
    ));

    UiRoots {
        menu,
        hud,
        pause,
        gameover,
        banner,
        toast,
    }
}

fn build_menu(commands: &mut Commands, root: Entity, art: &Art) {
    add_sprite(
        commands,
        root,
        art.glow.clone(),
        Vec2::new(0.0, 300.0),
        Some(Vec2::new(1200.0, 420.0)),
        -1.0,
        Color::srgba(1.0, 0.76, 0.38, 0.10),
    );
    add_title_text(
        commands,
        root,
        art,
        "BEJEWELED",
        128.0,
        color_gold(),
        Vec2::new(0.0, 300.0),
        5.0,
    );
    add_text(
        commands,
        root,
        art,
        "R U S T   E D I T I O N",
        22.0,
        color_ice(),
        FontKind::Ui,
        Vec2::new(0.0, 214.0),
        6.0,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        root,
        art,
        "M A T C H   ·   C A S C A D E   ·   S H I N E",
        14.0,
        Color::srgba(0.94, 0.80, 0.50, 0.85),
        FontKind::Bold,
        Vec2::new(0.0, 181.0),
        6.0,
        Anchor::Center,
        None,
    );
    add_sprite(
        commands,
        root,
        art.ornament.clone(),
        Vec2::new(0.0, 158.0),
        Some(Vec2::new(620.0, 29.0)),
        6.0,
        Color::WHITE,
    );

    // Floating jewels framing the title.
    let decorations = [
        (Vec2::new(-694.0, 280.0), 4usize, 96.0, 0.3),
        (Vec2::new(690.0, 308.0), 0usize, 112.0, 1.7),
        (Vec2::new(-658.0, -158.0), 3usize, 74.0, 3.1),
        (Vec2::new(662.0, -232.0), 5usize, 88.0, 4.5),
    ];
    for (pos, color, size, phase) in decorations {
        let tint = gem_color(color);
        add_sprite(
            commands,
            root,
            art.glow.clone(),
            pos,
            Some(Vec2::splat(size * 2.2)),
            0.5,
            Color::srgba(
                tint.to_srgba().red,
                tint.to_srgba().green,
                tint.to_srgba().blue,
                0.10,
            ),
        );
        let gem = add_sprite(
            commands,
            root,
            art.gems[color].clone(),
            pos,
            Some(Vec2::splat(size)),
            1.0,
            Color::srgba(1.0, 1.0, 1.0, 0.82),
        );
        commands.entity(gem).insert(crate::fx::Bob {
            base: pos,
            amp: 7.0,
            speed: 0.32,
            phase,
            spin: 0.035,
            breathe: 0.015,
        });
    }

    let card_x = [-390.0, 0.0, 390.0];
    for (i, mode) in Mode::ALL.iter().enumerate() {
        build_mode_card(commands, root, art, Vec2::new(card_x[i], -58.0), *mode);
    }

    add_text(
        commands,
        root,
        art,
        "Click a mode to begin",
        16.0,
        color_muted(),
        FontKind::Ui,
        Vec2::new(0.0, -356.0),
        8.0,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        root,
        art,
        "ENTER CLASSIC   ·   1 / 2 / 3   ·   M  SOUND",
        12.0,
        Color::srgba(0.62, 0.71, 0.88, 0.6),
        FontKind::Bold,
        Vec2::new(0.0, -386.0),
        8.0,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        root,
        art,
        "AN ORIGINAL TRIBUTE · HANDCRAFTED IN RUST WITH BEVY",
        10.0,
        Color::srgba(0.55, 0.62, 0.78, 0.45),
        FontKind::Ui,
        Vec2::new(0.0, -446.0),
        8.0,
        Anchor::Center,
        None,
    );
}

fn build_mode_card(commands: &mut Commands, parent: Entity, art: &Art, center: Vec2, mode: Mode) {
    let idx = mode.index();
    let icon_index = [0usize, 1, 3][idx];
    let accent = gem_color(icon_index);
    let card = commands
        .spawn((
            Sprite {
                image: art.cards[idx].clone(),
                custom_size: Some(Vec2::new(360.0, 380.0)),
                color: Color::WHITE,
                ..default()
            },
            Transform::from_xyz(center.x, center.y, 30.0),
            Anchor::Center,
            Clickable {
                action: Action::Start(mode),
                size: Vec2::new(360.0, 380.0),
                screen: Screen::Menu,
            },
            ButtonAnim::default(),
        ))
        .id();
    commands.entity(card).set_parent(parent);
    add_sprite(
        commands,
        card,
        art.glow.clone(),
        Vec2::new(0.0, 104.0),
        Some(Vec2::splat(220.0)),
        0.05,
        Color::srgba(
            accent.to_srgba().red,
            accent.to_srgba().green,
            accent.to_srgba().blue,
            0.22,
        ),
    );
    let gem = add_sprite(
        commands,
        card,
        art.gems[icon_index].clone(),
        Vec2::new(0.0, 104.0),
        Some(Vec2::splat(132.0)),
        0.2,
        Color::WHITE,
    );
    commands.entity(gem).insert(crate::fx::Bob {
        base: Vec2::new(0.0, 104.0),
        amp: 3.5,
        speed: 0.9,
        phase: idx as f32 * 2.0,
        spin: 0.0,
        breathe: 0.012,
    });
    match mode {
        Mode::Lightning => {
            add_sprite(
                commands,
                card,
                art.star_badge.clone(),
                Vec2::new(46.0, 140.0),
                Some(Vec2::splat(48.0)),
                0.3,
                Color::WHITE,
            );
        }
        Mode::Zen => {
            add_sprite(
                commands,
                card,
                art.hyper_halo.clone(),
                Vec2::new(0.0, 104.0),
                Some(Vec2::splat(176.0)),
                0.12,
                Color::srgba(1.0, 1.0, 1.0, 0.5),
            );
        }
        Mode::Classic => {}
    }
    add_text(
        commands,
        card,
        art,
        mode.name(),
        34.0,
        color_cream(),
        FontKind::Title,
        Vec2::new(0.0, 5.0),
        0.4,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        card,
        art,
        mode.tagline(),
        11.0,
        mode_accent(mode),
        FontKind::Bold,
        Vec2::new(0.0, -30.0),
        0.4,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        card,
        art,
        mode.description(),
        16.0,
        color_muted(),
        FontKind::Ui,
        Vec2::new(0.0, -78.0),
        0.4,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        card,
        art,
        "BEST 0",
        14.0,
        color_ice(),
        FontKind::Bold,
        Vec2::new(0.0, -132.0),
        0.4,
        Anchor::Center,
        Some(Label::MenuBest(mode)),
    );
    add_text(
        commands,
        card,
        art,
        "PLAY",
        17.0,
        mode_accent(mode),
        FontKind::Bold,
        Vec2::new(0.0, -162.0),
        0.4,
        Anchor::Center,
        None,
    );
}

fn build_hud(commands: &mut Commands, root: Entity, art: &Art) {
    let glow = add_sprite(
        commands,
        root,
        art.glow.clone(),
        Vec2::new(0.0, -10.0),
        Some(Vec2::splat(880.0)),
        -2.0,
        Color::srgba(0.18, 0.35, 0.75, 0.16),
    );
    commands.entity(glow).insert(HudGlow);
    add_sprite(
        commands,
        root,
        art.hud_panel.clone(),
        Vec2::ZERO,
        None,
        0.0,
        Color::WHITE,
    );
    add_title_text(
        commands,
        root,
        art,
        "BEJEWELED",
        50.0,
        color_gold(),
        Vec2::new(0.0, 330.0),
        10.0,
    );
    add_text(
        commands,
        root,
        art,
        "R U S T   E D I T I O N",
        12.0,
        color_ice(),
        FontKind::Ui,
        Vec2::new(0.0, 294.0),
        10.0,
        Anchor::Center,
        None,
    );
    add_sprite(
        commands,
        root,
        art.ornament.clone(),
        Vec2::new(0.0, 270.0),
        Some(Vec2::new(340.0, 16.0)),
        10.0,
        Color::WHITE,
    );
    add_sprite(
        commands,
        root,
        art.pill.clone(),
        Vec2::new(0.0, 232.0),
        Some(Vec2::new(220.0, 42.0)),
        10.0,
        Color::WHITE,
    );
    add_text(
        commands,
        root,
        art,
        "CLASSIC",
        16.0,
        color_gold(),
        FontKind::Bold,
        Vec2::new(0.0, 233.0),
        11.0,
        Anchor::Center,
        Some(Label::ModeName),
    );
    add_text(
        commands,
        root,
        art,
        "SCORE",
        13.0,
        color_ice(),
        FontKind::Bold,
        Vec2::new(0.0, 185.0),
        10.0,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        root,
        art,
        "0",
        56.0,
        color_cream(),
        FontKind::Bold,
        Vec2::new(0.0, 141.0),
        10.0,
        Anchor::Center,
        Some(Label::Score),
    );
    add_text(
        commands,
        root,
        art,
        "BEST 0",
        15.0,
        color_gold(),
        FontKind::Bold,
        Vec2::new(0.0, 95.0),
        10.0,
        Anchor::Center,
        Some(Label::Best),
    );
    gold_line(
        commands,
        root,
        art,
        Vec2::new(0.0, 74.0),
        Vec2::new(460.0, 1.0),
        0.18,
    );

    add_text(
        commands,
        root,
        art,
        "LEVEL",
        12.0,
        color_muted(),
        FontKind::Bold,
        Vec2::new(-226.0, 50.0),
        10.0,
        Anchor::CenterLeft,
        Some(Label::LevelCaption),
    );
    add_text(
        commands,
        root,
        art,
        "GOAL 0",
        12.0,
        color_gold(),
        FontKind::Bold,
        Vec2::new(226.0, 50.0),
        10.0,
        Anchor::CenterRight,
        Some(Label::Goal),
    );
    add_text(
        commands,
        root,
        art,
        "LEVEL 1",
        40.0,
        color_cream(),
        FontKind::Bold,
        Vec2::new(0.0, 4.0),
        10.0,
        Anchor::Center,
        Some(Label::Level),
    );

    add_sprite(
        commands,
        root,
        art.white.clone(),
        Vec2::new(0.0, -32.0),
        Some(Vec2::new(460.0, 15.0)),
        10.0,
        Color::srgba(0.01, 0.02, 0.06, 0.9),
    );
    let trim_top = add_sprite(
        commands,
        root,
        art.white.clone(),
        Vec2::new(0.0, -25.0),
        Some(Vec2::new(462.0, 1.0)),
        10.1,
        Color::srgba(0.96, 0.8, 0.45, 0.22),
    );
    commands.entity(trim_top).insert(BarTrim { alpha: 0.22 });
    let trim_bottom = add_sprite(
        commands,
        root,
        art.white.clone(),
        Vec2::new(0.0, -39.0),
        Some(Vec2::new(462.0, 1.0)),
        10.1,
        Color::srgba(0.96, 0.8, 0.45, 0.12),
    );
    commands.entity(trim_bottom).insert(BarTrim { alpha: 0.12 });
    let fill = commands
        .spawn((
            Sprite {
                image: art.white.clone(),
                custom_size: Some(Vec2::new(456.0, 9.0)),
                color: color_gold(),
                anchor: Anchor::CenterLeft,
                ..default()
            },
            Transform::from_xyz(-228.0, -32.0, 10.2),
            BarFill,
        ))
        .id();
    commands.entity(fill).set_parent(root);

    // Zen replaces the progress strip with a calm, endless jade band.
    let band = add_sprite(
        commands,
        root,
        art.white.clone(),
        Vec2::new(0.0, -32.0),
        Some(Vec2::new(460.0, 30.0)),
        10.15,
        Color::srgba(0.02, 0.17, 0.13, 0.88),
    );
    commands.entity(band).insert((ZenOnly, EndlessBand));
    let shimmer = add_sprite(
        commands,
        root,
        art.glow.clone(),
        Vec2::new(0.0, -32.0),
        Some(Vec2::new(200.0, 44.0)),
        10.16,
        Color::srgba(0.40, 1.0, 0.72, 0.10),
    );
    commands.entity(shimmer).insert((ZenOnly, EndlessShimmer));
    let rule = add_text(
        commands,
        root,
        art,
        "NO GAME OVER  ·  AUTO-SHUFFLE",
        11.0,
        color_jade_soft(),
        FontKind::Bold,
        Vec2::new(0.0, -32.0),
        10.18,
        Anchor::Center,
        None,
    );
    commands.entity(rule).insert(ZenOnly);

    add_button(
        commands,
        root,
        art,
        Vec2::new(-158.0, -103.0),
        Vec2::new(140.0, 44.0),
        "HINT · H",
        Action::Hint,
        Screen::Playing,
        13.0,
        None,
        20.0,
    );
    add_button(
        commands,
        root,
        art,
        Vec2::new(0.0, -103.0),
        Vec2::new(140.0, 44.0),
        "PAUSE",
        Action::Pause,
        Screen::Playing,
        13.0,
        None,
        20.0,
    );
    add_button(
        commands,
        root,
        art,
        Vec2::new(158.0, -103.0),
        Vec2::new(140.0, 44.0),
        "SOUND ON",
        Action::ToggleSound,
        Screen::Playing,
        12.0,
        Some(Label::SoundState),
        20.0,
    );
    gold_line(
        commands,
        root,
        art,
        Vec2::new(0.0, -150.0),
        Vec2::new(460.0, 1.0),
        0.14,
    );

    let tips = [
        "Click or drag a gem toward a neighbor",
        "Match 3 or more to score and build cascades",
        "Match 4 = Flame   ·   L / T of 5 = Star",
        "Match 5 in a row = Hypercube",
    ];
    for (i, tip) in tips.iter().enumerate() {
        add_text(
            commands,
            root,
            art,
            *tip,
            13.5,
            if i == 0 { color_ice() } else { color_muted() },
            FontKind::Ui,
            Vec2::new(0.0, -184.0 - i as f32 * 26.0),
            10.0,
            Anchor::Center,
            None,
        );
    }

    let legend = [
        (art.flame_badge.clone(), "FLAME", -150.0, color_gold()),
        (art.star_badge.clone(), "STAR", 0.0, color_gold()),
        (art.hyper.clone(), "HYPER", 150.0, color_ice()),
    ];
    for (image, name, x, col) in legend {
        add_sprite(
            commands,
            root,
            image,
            Vec2::new(x, -310.0),
            Some(Vec2::splat(42.0)),
            10.0,
            Color::WHITE,
        );
        add_text(
            commands,
            root,
            art,
            name,
            9.0,
            col,
            FontKind::Bold,
            Vec2::new(x, -338.0),
            10.0,
            Anchor::Center,
            None,
        );
    }
    add_text(
        commands,
        root,
        art,
        "H  HINT     ·     M  MUTE     ·     ESC  PAUSE",
        11.0,
        color_muted(),
        FontKind::Bold,
        Vec2::new(0.0, -374.0),
        10.0,
        Anchor::Center,
        None,
    );
}

fn build_pause(commands: &mut Commands, root: Entity, art: &Art) {
    add_sprite(
        commands,
        root,
        art.white.clone(),
        Vec2::ZERO,
        Some(Vec2::new(2200.0, 1400.0)),
        500.0,
        Color::srgba(0.005, 0.008, 0.02, 0.86),
    );
    add_sprite(
        commands,
        root,
        art.dialog.clone(),
        Vec2::ZERO,
        None,
        501.0,
        Color::WHITE,
    );
    add_title_text(
        commands,
        root,
        art,
        "PAUSED",
        62.0,
        color_gold(),
        Vec2::new(0.0, 188.0),
        510.0,
    );
    add_text(
        commands,
        root,
        art,
        "THE GEMS WILL WAIT",
        13.0,
        color_ice(),
        FontKind::Bold,
        Vec2::new(0.0, 146.0),
        510.0,
        Anchor::Center,
        None,
    );
    add_sprite(
        commands,
        root,
        art.ornament.clone(),
        Vec2::new(0.0, 124.0),
        Some(Vec2::new(420.0, 20.0)),
        510.0,
        Color::WHITE,
    );
    add_text(
        commands,
        root,
        art,
        "SCORE",
        11.0,
        color_muted(),
        FontKind::Bold,
        Vec2::new(0.0, 88.0),
        510.0,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        root,
        art,
        "0",
        42.0,
        color_cream(),
        FontKind::Bold,
        Vec2::new(0.0, 50.0),
        510.0,
        Anchor::Center,
        Some(Label::PauseScore),
    );
    add_text(
        commands,
        root,
        art,
        "CLASSIC",
        15.0,
        color_gold(),
        FontKind::Bold,
        Vec2::new(0.0, 12.0),
        510.0,
        Anchor::Center,
        Some(Label::PauseMode),
    );
    add_primary_button(
        commands,
        root,
        art,
        Vec2::new(0.0, -58.0),
        Vec2::new(300.0, 52.0),
        "CONTINUE",
        Action::Resume,
        Screen::Paused,
        16.0,
        520.0,
    );
    add_button(
        commands,
        root,
        art,
        Vec2::new(0.0, -122.0),
        Vec2::new(300.0, 52.0),
        "RESTART",
        Action::Restart,
        Screen::Paused,
        16.0,
        None,
        520.0,
    );
    add_button(
        commands,
        root,
        art,
        Vec2::new(0.0, -186.0),
        Vec2::new(300.0, 52.0),
        "MAIN MENU",
        Action::Menu,
        Screen::Paused,
        16.0,
        None,
        520.0,
    );
    add_text(
        commands,
        root,
        art,
        "ESC TO RESUME",
        10.0,
        Color::srgba(0.62, 0.71, 0.88, 0.55),
        FontKind::Bold,
        Vec2::new(0.0, -224.0),
        510.0,
        Anchor::Center,
        None,
    );
}

fn build_gameover(commands: &mut Commands, root: Entity, art: &Art) {
    add_sprite(
        commands,
        root,
        art.white.clone(),
        Vec2::ZERO,
        Some(Vec2::new(2200.0, 1400.0)),
        600.0,
        Color::srgba(0.005, 0.008, 0.02, 0.90),
    );
    add_sprite(
        commands,
        root,
        art.dialog_wide.clone(),
        Vec2::new(0.0, -2.0),
        None,
        601.0,
        Color::WHITE,
    );
    add_sprite(
        commands,
        root,
        art.star_badge.clone(),
        Vec2::new(0.0, 285.0),
        Some(Vec2::splat(44.0)),
        610.0,
        Color::WHITE,
    );
    add_title_text(
        commands,
        root,
        art,
        "GAME OVER",
        62.0,
        color_gold(),
        Vec2::new(0.0, 238.0),
        610.0,
    );
    add_text(
        commands,
        root,
        art,
        "CLASSIC",
        14.0,
        color_muted(),
        FontKind::Bold,
        Vec2::new(0.0, 198.0),
        610.0,
        Anchor::Center,
        Some(Label::GameOverMode),
    );
    add_text(
        commands,
        root,
        art,
        "",
        18.0,
        color_gold(),
        FontKind::Bold,
        Vec2::new(0.0, 160.0),
        610.0,
        Anchor::Center,
        Some(Label::NewBest),
    );
    add_text(
        commands,
        root,
        art,
        "FINAL SCORE",
        11.0,
        color_muted(),
        FontKind::Bold,
        Vec2::new(0.0, 120.0),
        610.0,
        Anchor::Center,
        None,
    );
    add_text(
        commands,
        root,
        art,
        "0",
        72.0,
        color_cream(),
        FontKind::Bold,
        Vec2::new(0.0, 68.0),
        610.0,
        Anchor::Center,
        Some(Label::GameOverScore),
    );
    add_text(
        commands,
        root,
        art,
        "BEST 0",
        14.0,
        color_gold(),
        FontKind::Bold,
        Vec2::new(0.0, 12.0),
        610.0,
        Anchor::Center,
        Some(Label::GameOverBest),
    );
    add_text(
        commands,
        root,
        art,
        "",
        13.0,
        color_muted(),
        FontKind::Ui,
        Vec2::new(0.0, -44.0),
        610.0,
        Anchor::Center,
        Some(Label::GameOverStats),
    );
    add_primary_button(
        commands,
        root,
        art,
        Vec2::new(0.0, -124.0),
        Vec2::new(320.0, 54.0),
        "PLAY AGAIN",
        Action::Restart,
        Screen::GameOver,
        16.0,
        620.0,
    );
    add_button(
        commands,
        root,
        art,
        Vec2::new(0.0, -190.0),
        Vec2::new(320.0, 54.0),
        "MAIN MENU",
        Action::Menu,
        Screen::GameOver,
        16.0,
        None,
        620.0,
    );
    add_text(
        commands,
        root,
        art,
        "ONE MORE CASCADE?",
        10.0,
        Color::srgba(0.62, 0.71, 0.88, 0.5),
        FontKind::Bold,
        Vec2::new(0.0, -258.0),
        610.0,
        Anchor::Center,
        None,
    );
}

fn build_banner(commands: &mut Commands, root: Entity, art: &Art) {
    commands.entity(root).insert(BannerRoot);
    let glow = add_sprite(
        commands,
        root,
        art.glow.clone(),
        Vec2::ZERO,
        Some(Vec2::new(1000.0, 300.0)),
        -1.0,
        Color::srgba(1.0, 0.75, 0.32, 0.16),
    );
    commands.entity(glow).insert(BannerGlow);
    add_sprite(
        commands,
        root,
        art.banner.clone(),
        Vec2::ZERO,
        Some(Vec2::new(900.0, 170.0)),
        0.0,
        Color::WHITE,
    );
    add_text(
        commands,
        root,
        art,
        "LEVEL 1",
        54.0,
        color_gold(),
        FontKind::Title,
        Vec2::new(0.0, 14.0),
        1.0,
        Anchor::Center,
        Some(Label::BannerTitle),
    );
    add_text(
        commands,
        root,
        art,
        "BONUS",
        16.0,
        color_ice(),
        FontKind::Bold,
        Vec2::new(0.0, -44.0),
        1.0,
        Anchor::Center,
        Some(Label::BannerSub),
    );
}

fn build_toast(commands: &mut Commands, root: Entity, art: &Art) {
    commands.entity(root).insert(ToastRoot);
    add_sprite(
        commands,
        root,
        art.toast.clone(),
        Vec2::ZERO,
        None,
        0.0,
        Color::WHITE,
    );
    add_text(
        commands,
        root,
        art,
        "",
        15.0,
        color_ivory(),
        FontKind::Bold,
        Vec2::new(0.0, 1.0),
        1.0,
        Anchor::Center,
        Some(Label::ToastText),
    );
}

fn color_ivory() -> Color {
    Color::srgb(0.97, 0.94, 0.85)
}

fn color_jade() -> Color {
    Color::srgb(0.38, 0.98, 0.68)
}

fn color_jade_soft() -> Color {
    Color::srgb(0.58, 0.88, 0.73)
}

/// The accent colour for each mode: Classic gold, Lightning ice, Zen jade.
fn mode_accent(mode: Mode) -> Color {
    match mode {
        Mode::Classic => color_gold(),
        Mode::Lightning => color_ice(),
        Mode::Zen => color_jade(),
    }
}

fn gem_color(index: usize) -> Color {
    let p = &crate::art::GEM_PALETTES[index % 7];
    Color::srgb(p.glow[0], p.glow[1], p.glow[2])
}

pub fn sync_visibility(game: Res<Game>, roots: Res<UiRoots>, mut q: Query<&mut Visibility>) {
    let set = |q: &mut Query<&mut Visibility>, entity: Entity, visible: bool| {
        if let Ok(mut v) = q.get_mut(entity) {
            *v = if visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    };
    set(&mut q, roots.menu, game.screen == Screen::Menu);
    set(&mut q, roots.hud, game.screen.shows_hud());
    set(&mut q, roots.pause, game.screen == Screen::Paused);
    set(&mut q, roots.gameover, game.screen == Screen::GameOver);
    set(
        &mut q,
        roots.banner,
        game.screen == Screen::Playing && game.banner_timer > 0.0,
    );
    set(
        &mut q,
        roots.toast,
        game.screen == Screen::Playing && game.toast.is_some(),
    );
}

pub fn update_labels(
    game: Res<Game>,
    mut q: Query<(&UiLabel, &mut Text2d, &mut TextColor, &mut TextFont)>,
) {
    for (label, mut text, mut color, mut font) in &mut q {
        let mut new_color = color_cream();
        let new = match label.0 {
            Label::Score => {
                new_color = color_cream();
                format_score(game.shown_score as u64)
            }
            Label::Best => {
                new_color = color_gold();
                format!(
                    "BEST {}",
                    format_score(game.best[game.mode.index()].max(game.score))
                )
            }
            Label::Level => match game.mode {
                Mode::Classic => format!("LEVEL {}", game.level),
                Mode::Lightning => {
                    if game.time_left <= 10.0 {
                        new_color = color_red();
                    }
                    format_time(game.time_left)
                }
                Mode::Zen => {
                    new_color = color_jade();
                    "∞".to_string()
                }
            },
            Label::LevelCaption => {
                new_color = color_muted();
                match game.mode {
                    Mode::Classic => "LEVEL",
                    Mode::Lightning => "TIME LEFT",
                    Mode::Zen => {
                        new_color = color_jade_soft();
                        "ENDLESS"
                    }
                }
                .to_string()
            }
            Label::Goal => {
                new_color = color_gold();
                match game.mode {
                    Mode::Classic => format!("GOAL {}", format_score(game.level_base + game.goal)),
                    Mode::Lightning => format!(
                        "BEST {}",
                        format_score(game.best[game.mode.index()].max(game.score))
                    ),
                    Mode::Zen => {
                        new_color = color_jade_soft();
                        "NO TIMER".to_string()
                    }
                }
            }
            Label::ModeName => {
                new_color = mode_accent(game.mode);
                game.mode.name().to_string()
            }
            Label::SoundState => {
                new_color = if game.muted {
                    color_muted()
                } else {
                    color_gold()
                };
                if game.muted {
                    "SOUND OFF".to_string()
                } else {
                    "SOUND ON".to_string()
                }
            }
            Label::MenuBest(mode) => {
                new_color = color_ice();
                let best = game.best[mode.index()];
                if best == 0 {
                    "NO RECORD YET".to_string()
                } else {
                    format!("BEST {}", format_score(best))
                }
            }
            Label::PauseScore => {
                new_color = color_cream();
                format_score(game.score)
            }
            Label::PauseMode => {
                new_color = color_gold();
                game.mode.name().to_string()
            }
            Label::GameOverMode => {
                new_color = color_muted();
                format!("{}  ·  {}", game.mode.name(), game.over_reason)
            }
            Label::GameOverScore => {
                new_color = color_cream();
                format_score(game.score)
            }
            Label::GameOverBest => {
                new_color = color_gold();
                format!("BEST {}", format_score(game.best[game.mode.index()]))
            }
            Label::GameOverStats => {
                new_color = color_muted();
                format!(
                    "GEMS {}   ·   MOVES {}   ·   BEST CASCADE x{}",
                    format_score(game.gems_cleared),
                    game.moves,
                    game.best_cascade
                )
            }
            Label::NewBest => {
                new_color = color_gold();
                if game.new_best {
                    "NEW BEST!".to_string()
                } else {
                    String::new()
                }
            }
            Label::BannerTitle => {
                new_color = mode_accent(game.mode);
                game.banner_title.clone()
            }
            Label::BannerSub => {
                new_color = if game.mode == Mode::Zen {
                    color_jade_soft()
                } else {
                    color_ice()
                };
                game.banner_sub.clone()
            }
            Label::ToastText => {
                new_color = color_ivory();
                game.toast
                    .as_ref()
                    .map(|(s, _)| s.clone())
                    .unwrap_or_default()
            }
        };
        if matches!(label.0, Label::Level) {
            let size = if game.mode == Mode::Zen { 58.0 } else { 40.0 };
            if (font.font_size - size).abs() > 0.01 {
                font.font_size = size;
            }
        }
        if text.0 != new {
            text.0 = new;
        }
        let c = new_color.to_srgba();
        let old = color.0.to_srgba();
        if (old.red - c.red).abs() > 0.002
            || (old.green - c.green).abs() > 0.002
            || (old.blue - c.blue).abs() > 0.002
        {
            color.0 = new_color;
        }
    }
}

pub fn update_bar(
    game: Res<Game>,
    mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<BarFill>>,
) {
    let pct = match game.mode {
        Mode::Classic => {
            let progress = (game.shown_score - game.level_base as f32) / game.goal.max(1) as f32;
            progress.clamp(0.0, 1.0)
        }
        Mode::Lightning => (game.time_left / game.lightning_start.max(1.0)).clamp(0.0, 1.0),
        Mode::Zen => 0.0,
    };
    for (mut tf, mut sprite, mut visibility) in &mut q {
        let visible = game.mode != Mode::Zen;
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if !visible {
            continue;
        }
        tf.scale.x = pct.max(0.001);
        let (r, g, b) = match game.mode {
            Mode::Classic => (0.98, 0.82, 0.42),
            Mode::Lightning => {
                if game.time_left <= 10.0 {
                    (1.0, 0.25, 0.24)
                } else if game.time_left <= 25.0 {
                    (1.0, 0.58, 0.25)
                } else {
                    (0.40, 0.86, 1.0)
                }
            }
            Mode::Zen => (0.38, 1.0, 0.72),
        };
        sprite.color = Color::srgb(r, g, b);
    }
}

/// Applies the per-mode accent: Zen gets a jade panel glow, jade endless band and
/// jade labels, while Classic and Lightning keep their gold and ice treatment.
pub fn update_mode_hud(
    game: Res<Game>,
    mut zen: Query<&mut Visibility, With<ZenOnly>>,
    mut trims: Query<&mut Visibility, (With<BarTrim>, Without<ZenOnly>)>,
    mut sprites: Query<(
        &mut Sprite,
        Option<&HudGlow>,
        Option<&BannerGlow>,
        Option<&BarTrim>,
    )>,
) {
    let zen_on = game.mode == Mode::Zen;
    for mut visibility in &mut zen {
        *visibility = if zen_on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut visibility in &mut trims {
        *visibility = if zen_on {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    let accent = mode_accent(game.mode).to_srgba();
    let (gr, gg, gb, ga) = match game.mode {
        Mode::Classic => (0.18, 0.35, 0.75, 0.16),
        Mode::Lightning => (0.22, 0.55, 1.0, 0.18),
        Mode::Zen => (0.12, 0.62, 0.42, 0.14),
    };
    let (br, bg, bb, ba) = match game.mode {
        Mode::Classic => (1.0, 0.75, 0.32, 0.16),
        Mode::Lightning => (0.35, 0.75, 1.0, 0.16),
        Mode::Zen => (0.25, 0.95, 0.62, 0.18),
    };

    for (mut sprite, hud_glow, banner_glow, trim) in &mut sprites {
        if hud_glow.is_some() {
            sprite.color = Color::srgba(gr, gg, gb, ga);
        }
        if banner_glow.is_some() {
            sprite.color = Color::srgba(br, bg, bb, ba);
        }
        if let Some(trim) = trim {
            sprite.color = Color::srgba(accent.red, accent.green, accent.blue, trim.alpha);
        }
    }
}

/// The Zen band breathes gently while a soft highlight sweeps along it.
pub fn animate_endless_band(
    time: Res<Time>,
    mut bands: Query<&mut Sprite, (With<EndlessBand>, Without<EndlessShimmer>)>,
    mut shimmers: Query<
        (&mut Transform, &mut Sprite),
        (With<EndlessShimmer>, Without<EndlessBand>),
    >,
) {
    let t = time.elapsed_secs();
    for mut sprite in &mut bands {
        sprite.color = Color::srgba(0.02, 0.17, 0.13, 0.84 + 0.05 * (t * 1.4).sin());
    }
    for (mut tf, mut sprite) in &mut shimmers {
        let sweep = ((t * 0.28).fract() * 2.0 - 1.0).clamp(-1.0, 1.0);
        tf.translation.x = sweep * 150.0;
        let edge = 1.0 - sweep.abs().powi(2);
        sprite.color = Color::srgba(0.40, 1.0, 0.72, 0.10 * edge);
    }
}

pub fn animate_banner(game: Res<Game>, mut q: Query<&mut Transform, With<BannerRoot>>) {
    for mut tf in &mut q {
        let elapsed = game.banner_total - game.banner_timer;
        let pop = if elapsed < 0.2 {
            ease_out_back((elapsed / 0.2).clamp(0.0, 1.0))
        } else if game.banner_timer < 0.25 {
            (game.banner_timer / 0.25).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let s = 0.82 + 0.18 * pop;
        tf.scale = Vec3::new(s, s, 1.0);
        tf.translation.y = 10.0 + (1.0 - pop) * 26.0;
    }
}

pub fn update_danger(
    game: Res<Game>,
    time: Res<Time>,
    mut q: Query<&mut Sprite, With<DangerOverlay>>,
) {
    let active = game.screen == Screen::Playing
        && game.mode == Mode::Lightning
        && game.time_left <= 10.0
        && game.time_left > 0.0;
    let pulse = 0.5 + 0.5 * (time.elapsed_secs() * 5.0).sin();
    for mut sprite in &mut q {
        sprite.color = Color::srgba(
            1.0,
            0.09,
            0.06,
            if active { 0.03 + 0.05 * pulse } else { 0.0 },
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_clicks(
    mut commands: Commands,
    game: Res<Game>,
    audio: Res<AudioAssets>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform), With<Camera2d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut pointer: ResMut<UiPointer>,
    mut actions: ResMut<UiActions>,
    mut q: Query<(
        Entity,
        &Clickable,
        &GlobalTransform,
        &mut ButtonAnim,
        &mut Transform,
        Option<&mut Sprite>,
    )>,
) {
    let cursor = windows
        .get_single()
        .ok()
        .and_then(|w| w.cursor_position())
        .and_then(|p| {
            camera
                .get_single()
                .ok()
                .and_then(|(cam, tf)| cam.viewport_to_world_2d(tf, p).ok())
        });

    let mut hovered = None;
    let mut hovered_action = None;
    if let Some(cursor) = cursor {
        for (e, clickable, gtf, _, _, _) in &q {
            if clickable.screen != game.screen {
                continue;
            }
            let center = gtf.translation().truncate();
            let half = clickable.size * 0.5;
            if cursor.x >= center.x - half.x
                && cursor.x <= center.x + half.x
                && cursor.y >= center.y - half.y
                && cursor.y <= center.y + half.y
            {
                hovered = Some(e);
                hovered_action = Some(clickable.action);
                break;
            }
        }
    }

    let dt = time.delta_secs().min(0.05);
    for (e, _, _, mut anim, mut tf, sprite) in &mut q {
        let target = if hovered == Some(e) { 1.0 } else { 0.0 };
        anim.hover += (target - anim.hover) * (dt * 14.0).min(1.0);
        let pressed = if pointer.pressed == Some(e) {
            0.012
        } else {
            0.0
        };
        let scale = 1.0 + anim.hover * 0.035 - pressed;
        tf.scale = Vec3::new(scale, scale, 1.0);
        if let Some(mut sprite) = sprite {
            let glow = anim.hover * 0.10;
            sprite.color = Color::srgb(1.0 + glow, 1.0 + glow * 0.9, 1.0 + glow * 0.6);
        }
    }

    if pointer.hovered != hovered {
        if hovered.is_some() && pointer.last_hovered != hovered && !game.muted {
            audio::play_sfx(&mut commands, &audio, Sfx::Hover, 0.16, 1.0);
        }
        pointer.last_hovered = hovered;
    }
    pointer.hovered = hovered;

    if mouse.just_pressed(MouseButton::Left) {
        pointer.pressed = hovered;
    }
    if mouse.just_released(MouseButton::Left) {
        if let Some(pressed) = pointer.pressed.take() {
            if hovered == Some(pressed) {
                if let Some(action) = hovered_action {
                    actions.0.push(action);
                    if !game.muted {
                        audio::play_sfx(&mut commands, &audio, Sfx::Click, 0.32, 1.0);
                    }
                }
            }
        }
    }
}
