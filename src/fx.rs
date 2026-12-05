//! Animation, particles, camera shake and floating text.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::board::Rng;
use crate::model::{ease_out_back, ease_out_cubic, smoothstep01};

#[derive(Resource, Default)]
pub struct Shake {
    pub trauma: f32,
    pub time: f32,
}

impl Shake {
    pub fn add(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).min(1.0);
    }
    pub fn clear(&mut self) {
        self.trauma = 0.0;
    }
}

#[derive(Component)]
pub struct Particle {
    pub vel: Vec2,
    pub gravity: f32,
    pub drag: f32,
    pub t: f32,
    pub dur: f32,
    pub size0: f32,
    pub size1: f32,
    pub color0: [f32; 4],
    pub color1: [f32; 4],
    pub spin: f32,
}

#[derive(Component)]
pub struct Shockwave {
    pub t: f32,
    pub dur: f32,
    pub start: f32,
    pub end: f32,
    pub color: [f32; 4],
}

#[derive(Component)]
pub struct FloatText {
    pub t: f32,
    pub dur: f32,
    pub rise: f32,
    pub base_color: Color,
    pub pop: bool,
}

#[derive(Component)]
pub struct Vanish {
    pub t: f32,
    pub delay: f32,
    pub base_color: Color,
}

#[derive(Component)]
pub struct SpawnPop {
    pub t: f32,
    pub delay: f32,
    pub overshoot: bool,
    pub base_y: f32,
    pub drop: f32,
}

#[derive(Component)]
pub struct Landed {
    pub strength: f32,
}

#[derive(Component)]
pub struct Fall {
    pub target_y: f32,
    pub vy: f32,
    pub delay: f32,
}

#[derive(Component)]
pub struct MoveTween {
    pub start: Vec2,
    pub end: Vec2,
    pub t: f32,
    pub dur: f32,
    pub arc: f32,
    pub spin: f32,
}

#[derive(Component)]
pub struct Squash {
    pub t: f32,
}

#[derive(Component)]
pub struct Bob {
    pub base: Vec2,
    pub amp: f32,
    pub speed: f32,
    pub phase: f32,
    pub spin: f32,
    pub breathe: f32,
}

#[derive(Component)]
pub struct Spin {
    pub speed: f32,
}

#[derive(Component)]
pub struct PulseAlpha {
    pub base: Color,
    pub amount: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct ScreenFlash {
    pub t: f32,
    pub dur: f32,
    pub color: Color,
}

/// Marks transient gameplay effects so they can be swept away on menu transitions.
#[derive(Component)]
pub struct GameplayFx;

pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Particle, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut p, mut tf, mut sprite) in &mut q {
        p.t += dt;
        if p.t >= p.dur {
            commands.entity(e).despawn();
            continue;
        }
        p.vel.y -= p.gravity * dt;
        let drag = (1.0 - p.drag * dt).max(0.0);
        p.vel *= drag;
        tf.translation.x += p.vel.x * dt;
        tf.translation.y += p.vel.y * dt;
        tf.rotation *= Quat::from_rotation_z(p.spin * dt);
        let u = p.t / p.dur;
        let size = p.size0 + (p.size1 - p.size0) * u;
        sprite.custom_size = Some(Vec2::splat(size));
        let fade = (1.0 - u).powf(1.35);
        let col = lerp_rgba(p.color0, p.color1, u);
        sprite.color = Color::srgba(col[0], col[1], col[2], col[3] * fade);
    }
}

pub fn update_shockwaves(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Shockwave, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut s, mut tf, mut sprite) in &mut q {
        s.t += dt;
        if s.t >= s.dur {
            commands.entity(e).despawn();
            continue;
        }
        let u = s.t / s.dur;
        let scale = s.start + (s.end - s.start) * ease_out_cubic(u);
        tf.scale = Vec3::splat(scale);
        let alpha = (1.0 - u).powf(1.4);
        sprite.color = Color::srgba(s.color[0], s.color[1], s.color[2], s.color[3] * alpha);
    }
}

pub fn update_float_text(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut FloatText, &mut Transform, &mut TextColor)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut f, mut tf, mut color) in &mut q {
        f.t += dt;
        if f.t >= f.dur {
            commands.entity(e).despawn();
            continue;
        }
        let u = f.t / f.dur;
        tf.translation.y += f.rise * dt * (1.0 - u * 0.6);
        if f.pop {
            let pop = if u < 0.16 {
                ease_out_back(u / 0.16)
            } else {
                1.0
            };
            let shrink = if u > 0.7 {
                1.0 - (u - 0.7) / 0.3 * 0.18
            } else {
                1.0
            };
            tf.scale = Vec3::splat(pop * shrink);
        }
        let fade = if u < 0.1 {
            u / 0.1
        } else if u > 0.62 {
            (1.0 - (u - 0.62) / 0.38).max(0.0)
        } else {
            1.0
        };
        let s = f.base_color.to_srgba();
        color.0 = Color::srgba(s.red, s.green, s.blue, s.alpha * fade);
    }
}

pub fn update_vanishing(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Vanish, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut v, mut tf, mut sprite) in &mut q {
        v.t += dt;
        if v.t < v.delay {
            continue;
        }
        let t = (v.t - v.delay) / 0.30;
        if t >= 1.0 {
            commands.entity(e).despawn_recursive();
            continue;
        }
        let flash = if t < 0.22 {
            t / 0.22
        } else {
            1.0 - (t - 0.22) / 0.78
        };
        let base = v.base_color.to_srgba();
        let k = (1.0 - flash).max(0.0);
        sprite.color = Color::srgba(
            base.red * k + (1.0 - k),
            base.green * k + (1.0 - k),
            base.blue * k + (1.0 - k),
            base.alpha,
        );
        let s = (1.0 - t).powf(0.7) * 1.06;
        tf.scale = Vec3::new(s, s, 1.0);
        tf.rotation *= Quat::from_rotation_z(dt * (3.0 + t * 7.0));
    }
}

pub fn update_spawn_pop(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut SpawnPop, &mut Transform, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut p, mut tf, mut sprite) in &mut q {
        p.t += dt;
        if p.t < p.delay {
            tf.scale = Vec3::splat(0.001);
            tf.translation.y = p.base_y + p.drop;
            sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.0);
            continue;
        }
        let t = ((p.t - p.delay) / 0.36).clamp(0.0, 1.0);
        let scale = if p.overshoot {
            ease_out_back(t)
        } else {
            ease_out_cubic(t)
        };
        tf.scale = Vec3::splat(scale);
        tf.translation.y = p.base_y + p.drop * (1.0 - ease_out_cubic(t));
        sprite.color = Color::srgba(1.0, 1.0, 1.0, t.clamp(0.0, 1.0));
        if t >= 1.0 {
            tf.scale = Vec3::ONE;
            tf.translation.y = p.base_y;
            sprite.color = Color::WHITE;
            if p.drop > 0.0 {
                commands.entity(e).insert(Landed { strength: 0.72 });
            }
            commands.entity(e).remove::<SpawnPop>();
        }
    }
}

pub fn update_falls(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Fall, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut f, mut tf) in &mut q {
        if f.delay > 0.0 {
            f.delay -= dt;
            continue;
        }
        f.vy += 4600.0 * dt;
        tf.translation.y -= f.vy * dt;
        if tf.translation.y <= f.target_y {
            tf.translation.y = f.target_y;
            commands.entity(e).remove::<Fall>();
            commands.entity(e).insert(Squash { t: 0.0 });
        }
    }
}

pub fn update_tweens(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut MoveTween, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut tween, mut tf) in &mut q {
        tween.t += dt;
        let u = (tween.t / tween.dur).clamp(0.0, 1.0);
        let eased = smoothstep01(u);
        let base = tween.start.lerp(tween.end, eased);
        let arc = (u * std::f32::consts::PI).sin() * tween.arc;
        tf.translation.x = base.x;
        tf.translation.y = base.y + arc;
        tf.rotation = Quat::from_rotation_z(tween.spin * (u * std::f32::consts::PI).sin());
        if u >= 1.0 {
            tf.translation.x = tween.end.x;
            tf.translation.y = tween.end.y;
            tf.rotation = Quat::IDENTITY;
            commands.entity(e).remove::<MoveTween>();
        }
    }
}

pub fn update_squash(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Squash, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut s, mut tf) in &mut q {
        s.t += dt;
        let u = (s.t / 0.28).clamp(0.0, 1.0);
        let wobble = (u * std::f32::consts::PI * 2.4).sin() * (1.0 - u) * 0.13;
        tf.scale = Vec3::new(1.0 + wobble * 0.5, 1.0 - wobble, 1.0);
        if u >= 1.0 {
            tf.scale = Vec3::ONE;
            commands.entity(e).remove::<Squash>();
        }
    }
}

pub fn update_decorative(
    time: Res<Time>,
    mut bob_q: Query<(&mut Bob, &mut Transform), Without<Spin>>,
    mut spin_q: Query<(&mut Spin, &mut Transform), Without<Bob>>,
) {
    let t = time.elapsed_secs();
    for (b, mut tf) in &mut bob_q {
        let phase = t * b.speed + b.phase;
        tf.translation.x = b.base.x + phase.sin() * b.amp;
        tf.translation.y = b.base.y + (phase * 0.77).cos() * b.amp * 0.55;
        tf.rotation = Quat::from_rotation_z(phase * b.spin);
        let s = 1.0 + (phase * 0.9).sin() * b.breathe;
        tf.scale = Vec3::new(s, s, 1.0);
    }
    for (s, mut tf) in &mut spin_q {
        tf.rotation *= Quat::from_rotation_z(s.speed * time.delta_secs());
    }
}

pub fn update_pulse_alpha(time: Res<Time>, mut q: Query<(&PulseAlpha, &mut Sprite)>) {
    let t = time.elapsed_secs();
    for (p, mut sprite) in &mut q {
        let a = (p.base.to_srgba().alpha + (t * p.speed + p.phase).sin() * p.amount).max(0.0);
        let s = p.base.to_srgba();
        sprite.color = Color::srgba(s.red, s.green, s.blue, a.min(1.0));
    }
}

pub fn update_camera_shake(
    time: Res<Time>,
    mut shake: ResMut<Shake>,
    mut camera: Query<&mut Transform, With<Camera2d>>,
) {
    if shake.trauma <= 0.0 {
        if let Ok(mut tf) = camera.get_single_mut() {
            tf.translation.x = 0.0;
            tf.translation.y = 0.0;
        }
        return;
    }
    shake.time += time.delta_secs();
    shake.trauma = (shake.trauma - time.delta_secs() * 1.9).max(0.0);
    let amount = shake.trauma * shake.trauma;
    let t = shake.time * 57.0;
    let dx = (t.sin() + (t * 1.7).sin() * 0.5) * 8.0 * amount;
    let dy = ((t * 1.13).cos() + (t * 2.31).sin() * 0.35) * 6.0 * amount;
    if let Ok(mut tf) = camera.get_single_mut() {
        tf.translation.x = dx;
        tf.translation.y = dy;
    }
}

pub fn update_screen_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut ScreenFlash, &mut Sprite)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut f, mut sprite) in &mut q {
        f.t += dt;
        if f.t >= f.dur {
            commands.entity(e).despawn();
            continue;
        }
        let u = f.t / f.dur;
        let a = (1.0 - u).powf(2.0);
        let c = f.color.to_srgba();
        sprite.color = Color::srgba(c.red, c.green, c.blue, c.alpha * a);
    }
}

pub fn spawn_burst(
    commands: &mut Commands,
    art: &Art,
    pos: Vec2,
    color: Color,
    count: usize,
    power: f32,
    rng: &mut Rng,
) {
    let base = color.to_srgba();
    for i in 0..count {
        let angle = rng.range(0.0, std::f32::consts::TAU);
        let speed = rng.range(power * 0.25, power);
        let sparkle = i % 3 != 0;
        let size = if sparkle {
            rng.range(9.0, 26.0)
        } else {
            rng.range(10.0, 22.0)
        };
        let texture = if sparkle {
            art.spark.clone()
        } else {
            art.shard.clone()
        };
        let c0 = if i % 5 == 0 {
            [1.0, 0.98, 0.9, 0.95]
        } else {
            [base.red, base.green, base.blue, 0.95]
        };
        let c1 = [base.red, base.green, base.blue, 0.0];
        commands.spawn((
            Sprite {
                image: texture,
                custom_size: Some(Vec2::splat(size)),
                color: Color::srgba(c0[0], c0[1], c0[2], c0[3]),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 70.0 + rng.range(0.0, 6.0))
                .with_rotation(Quat::from_rotation_z(rng.range(0.0, std::f32::consts::TAU))),
            Particle {
                vel: Vec2::new(angle.cos(), angle.sin()) * speed,
                gravity: if sparkle { 240.0 } else { 900.0 },
                drag: if sparkle { 1.3 } else { 0.5 },
                t: 0.0,
                dur: rng.range(0.45, 1.05),
                size0: size,
                size1: size * if sparkle { 0.1 } else { 0.55 },
                color0: c0,
                color1: c1,
                spin: rng.range(-9.0, 9.0),
            },
            GameplayFx,
        ));
    }
}

pub fn spawn_soft_sparkles(
    commands: &mut Commands,
    art: &Art,
    pos: Vec2,
    color: Color,
    count: usize,
    rng: &mut Rng,
) {
    let base = color.to_srgba();
    for _ in 0..count {
        let angle = rng.range(0.0, std::f32::consts::TAU);
        let radius = rng.range(4.0, 46.0);
        let at = pos + Vec2::new(angle.cos(), angle.sin()) * radius;
        let size = rng.range(7.0, 19.0);
        commands.spawn((
            Sprite {
                image: art.spark.clone(),
                custom_size: Some(Vec2::splat(size)),
                color: Color::srgba(base.red, base.green, base.blue, 0.9),
                ..default()
            },
            Transform::from_xyz(at.x, at.y, 72.0),
            Particle {
                vel: Vec2::new(angle.cos(), angle.sin()) * rng.range(8.0, 45.0)
                    + Vec2::Y * rng.range(15.0, 65.0),
                gravity: -40.0,
                drag: 1.4,
                t: 0.0,
                dur: rng.range(0.55, 1.2),
                size0: size,
                size1: size * 0.25,
                color0: [1.0, 1.0, 1.0, 0.95],
                color1: [base.red, base.green, base.blue, 0.0],
                spin: rng.range(-3.0, 3.0),
            },
            GameplayFx,
        ));
    }
}

pub fn spawn_ring(
    commands: &mut Commands,
    art: &Art,
    pos: Vec2,
    color: Color,
    start: f32,
    end: f32,
) {
    let c = color.to_srgba();
    commands.spawn((
        Sprite {
            image: art.ring.clone(),
            custom_size: Some(Vec2::splat(220.0)),
            color: Color::srgba(c.red, c.green, c.blue, 0.8),
            ..default()
        },
        Transform::from_xyz(pos.x, pos.y, 65.0),
        Shockwave {
            t: 0.0,
            dur: 0.55,
            start,
            end,
            color: [c.red, c.green, c.blue, 0.9],
        },
        GameplayFx,
    ));
}

pub fn spawn_float_text(
    commands: &mut Commands,
    art: &Art,
    text: impl Into<String>,
    pos: Vec2,
    color: Color,
    size: f32,
    big: bool,
) {
    commands.spawn((
        Text2d::new(text),
        TextFont {
            font: art.font_bold.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
        Anchor::Center,
        Transform::from_xyz(pos.x, pos.y, 125.0),
        FloatText {
            t: 0.0,
            dur: if big { 1.15 } else { 0.95 },
            rise: if big { 28.0 } else { 58.0 },
            base_color: color,
            pop: true,
        },
        GameplayFx,
    ));
}

pub fn spawn_screen_flash(commands: &mut Commands, art: &Art, color: Color, dur: f32) {
    commands.spawn((
        Sprite {
            image: art.white.clone(),
            custom_size: Some(Vec2::new(2200.0, 1400.0)),
            color,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 430.0),
        ScreenFlash { t: 0.0, dur, color },
        GameplayFx,
    ));
}

fn lerp_rgba(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}
