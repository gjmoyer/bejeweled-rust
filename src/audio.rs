//! A tiny software synthesizer. It renders every sound effect and both music
//! loops into 16-bit PCM WAVs on first launch, so the game ships without any
//! sampled audio and every sound is original.

use std::fs;
use std::path::{Path, PathBuf};

use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;

use crate::model::{Sfx, VoiceLine};

/// Fire a one-shot sound. Volume and speed are intentionally tiny variations so
/// repeated match sounds feel alive instead of mechanical.
pub fn play_sfx(commands: &mut Commands, assets: &AudioAssets, sfx: Sfx, volume: f32, speed: f32) {
    commands.spawn((
        AudioPlayer::new(assets.handle(sfx).clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::new(volume))
            .with_speed(speed),
    ));
}

/// Marks a voice clip so the music bus can duck beneath it.
#[derive(Component)]
pub struct AnnouncerVoice;

pub fn play_voice(commands: &mut Commands, assets: &AudioAssets, line: VoiceLine, volume: f32) {
    commands.spawn((
        AudioPlayer::new(assets.voice.handle(line).clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::new(volume)),
        AnnouncerVoice,
    ));
}

#[derive(Clone)]
pub struct VoiceAssets {
    good: Handle<AudioSource>,
    excellent: Handle<AudioSource>,
    spectacular: Handle<AudioSource>,
    unbelievable: Handle<AudioSource>,
    flame_gem: Handle<AudioSource>,
    star_gem: Handle<AudioSource>,
    hypercube: Handle<AudioSource>,
    time_bonus: Handle<AudioSource>,
    fight: Handle<AudioSource>,
    finish_it: Handle<AudioSource>,
    level_complete: Handle<AudioSource>,
    game_over: Handle<AudioSource>,
}

impl VoiceAssets {
    fn load(assets: &AssetServer) -> Self {
        let load = |name: &str| assets.load(format!("audio/voice_{name}.wav"));
        Self {
            good: load("good"),
            excellent: load("excellent"),
            spectacular: load("spectacular"),
            unbelievable: load("unbelievable"),
            flame_gem: load("flame_gem"),
            star_gem: load("star_gem"),
            hypercube: load("hypercube"),
            time_bonus: load("time_bonus"),
            fight: load("fight"),
            finish_it: load("finish_it"),
            level_complete: load("level_complete"),
            game_over: load("game_over"),
        }
    }

    pub fn handle(&self, line: VoiceLine) -> &Handle<AudioSource> {
        match line {
            VoiceLine::Good => &self.good,
            VoiceLine::Excellent => &self.excellent,
            VoiceLine::Spectacular => &self.spectacular,
            VoiceLine::Unbelievable => &self.unbelievable,
            VoiceLine::FlameGem => &self.flame_gem,
            VoiceLine::StarGem => &self.star_gem,
            VoiceLine::Hypercube => &self.hypercube,
            VoiceLine::TimeBonus => &self.time_bonus,
            VoiceLine::Fight => &self.fight,
            VoiceLine::FinishIt => &self.finish_it,
            VoiceLine::LevelComplete => &self.level_complete,
            VoiceLine::GameOver => &self.game_over,
        }
    }
}

const SR: u32 = 44_100;
const VERSION: &str = "gemfall-audio-v5";

#[derive(Resource, Clone)]
pub struct AudioAssets {
    pub menu_music: Handle<AudioSource>,
    pub game_music: Handle<AudioSource>,
    pub voice: VoiceAssets,
    click: Handle<AudioSource>,
    hover: Handle<AudioSource>,
    select: Handle<AudioSource>,
    swap: Handle<AudioSource>,
    invalid: Handle<AudioSource>,
    hint: Handle<AudioSource>,
    match_notes: [Handle<AudioSource>; 7],
    cascade: Handle<AudioSource>,
    flame: Handle<AudioSource>,
    star: Handle<AudioSource>,
    hyper: Handle<AudioSource>,
    levelup: Handle<AudioSource>,
    gameover: Handle<AudioSource>,
    clock: Handle<AudioSource>,
    tick: Handle<AudioSource>,
    shuffle: Handle<AudioSource>,
    start: Handle<AudioSource>,
    land: [Handle<AudioSource>; 3],
}

impl AudioAssets {
    pub fn load(assets: &AssetServer) -> Self {
        let load = |name: &str| assets.load(format!("audio/{name}.wav"));
        Self {
            menu_music: load("menu_music"),
            game_music: load("game_music"),
            voice: VoiceAssets::load(assets),
            click: load("click"),
            hover: load("hover"),
            select: load("select"),
            swap: load("swap"),
            invalid: load("invalid"),
            hint: load("hint"),
            match_notes: [
                load("match0"),
                load("match1"),
                load("match2"),
                load("match3"),
                load("match4"),
                load("match5"),
                load("match6"),
            ],
            cascade: load("cascade"),
            flame: load("flame"),
            star: load("star"),
            hyper: load("hyper"),
            levelup: load("levelup"),
            gameover: load("gameover"),
            clock: load("clock"),
            tick: load("tick"),
            shuffle: load("shuffle"),
            start: load("start"),
            land: [load("land0"), load("land1"), load("land2")],
        }
    }

    pub fn handle(&self, sfx: Sfx) -> &Handle<AudioSource> {
        match sfx {
            Sfx::Click => &self.click,
            Sfx::Hover => &self.hover,
            Sfx::Select => &self.select,
            Sfx::Swap => &self.swap,
            Sfx::Invalid => &self.invalid,
            Sfx::Hint => &self.hint,
            Sfx::Match0 => &self.match_notes[0],
            Sfx::Match1 => &self.match_notes[1],
            Sfx::Match2 => &self.match_notes[2],
            Sfx::Match3 => &self.match_notes[3],
            Sfx::Match4 => &self.match_notes[4],
            Sfx::Match5 => &self.match_notes[5],
            Sfx::Match6 => &self.match_notes[6],
            Sfx::Cascade => &self.cascade,
            Sfx::Flame => &self.flame,
            Sfx::Star => &self.star,
            Sfx::Hyper => &self.hyper,
            Sfx::LevelUp => &self.levelup,
            Sfx::GameOver => &self.gameover,
            Sfx::Clock => &self.clock,
            Sfx::Tick => &self.tick,
            Sfx::Shuffle => &self.shuffle,
            Sfx::Start => &self.start,
            Sfx::Land0 => &self.land[0],
            Sfx::Land1 => &self.land[1],
            Sfx::Land2 => &self.land[2],
        }
    }
}

fn audio_dir() -> PathBuf {
    crate::assets_dir().join("audio")
}

pub fn prepare_assets(force: bool) {
    let dir = audio_dir();
    if let Err(err) = fs::create_dir_all(&dir) {
        eprintln!("could not create audio directory: {err}");
        return;
    }
    let version_file = dir.join("VERSION");
    let current = fs::read_to_string(&version_file).unwrap_or_default();
    let all_names = all_sound_names();
    let complete = all_names
        .iter()
        .all(|name| dir.join(format!("{name}.wav")).exists());
    let stale = current.trim() != VERSION || !complete;
    if !force && !stale {
        return;
    }

    println!("Synthesizing original audio assets (one-time, ~20 seconds)...");
    for (i, name) in all_names.iter().enumerate() {
        let path = dir.join(format!("{name}.wav"));
        println!("  [{:>2}/{}] {name}", i + 1, all_names.len());
        let mix = if *name == "menu_music" {
            render_menu_music()
        } else if *name == "game_music" {
            render_game_music()
        } else {
            render_sfx_by_name(name)
        };
        write_wav(&path, &mix);
    }
    let _ = fs::write(version_file, VERSION);
    println!("Audio ready: {}", dir.display());
}

fn all_sound_names() -> Vec<&'static str> {
    vec![
        "click",
        "hover",
        "select",
        "swap",
        "invalid",
        "hint",
        "match0",
        "match1",
        "match2",
        "match3",
        "match4",
        "match5",
        "match6",
        "cascade",
        "flame",
        "star",
        "hyper",
        "levelup",
        "gameover",
        "clock",
        "tick",
        "shuffle",
        "start",
        "land0",
        "land1",
        "land2",
        "menu_music",
        "game_music",
    ]
}

fn render_sfx_by_name(name: &str) -> Mix {
    match name {
        "click" => sfx_click(),
        "hover" => sfx_hover(),
        "select" => sfx_select(),
        "swap" => sfx_swap(),
        "invalid" => sfx_invalid(),
        "hint" => sfx_hint(),
        "match0" => sfx_match(0),
        "match1" => sfx_match(1),
        "match2" => sfx_match(2),
        "match3" => sfx_match(3),
        "match4" => sfx_match(4),
        "match5" => sfx_match(5),
        "match6" => sfx_match(6),
        "cascade" => sfx_cascade(),
        "flame" => sfx_flame(),
        "star" => sfx_star(),
        "hyper" => sfx_hyper(),
        "levelup" => sfx_levelup(),
        "gameover" => sfx_gameover(),
        "clock" => sfx_clock(),
        "tick" => sfx_tick(),
        "shuffle" => sfx_shuffle(),
        "start" => sfx_start(),
        "land0" => sfx_land(0),
        "land1" => sfx_land(1),
        "land2" => sfx_land(2),
        _ => Mix::new(0.2, false),
    }
}

struct Mix {
    l: Vec<f32>,
    r: Vec<f32>,
    wrap: bool,
}

impl Mix {
    fn new(seconds: f32, wrap: bool) -> Self {
        let n = (seconds.max(0.01) * SR as f32).ceil() as usize;
        Self {
            l: vec![0.0; n],
            r: vec![0.0; n],
            wrap,
        }
    }

    fn len(&self) -> usize {
        self.l.len()
    }

    #[inline]
    fn add(&mut self, index: isize, left: f32, right: f32) {
        let n = self.l.len() as isize;
        let i = if self.wrap {
            index.rem_euclid(n)
        } else if index >= 0 && index < n {
            index
        } else {
            return;
        };
        self.l[i as usize] += left;
        self.r[i as usize] += right;
    }

    fn peak(&self) -> f32 {
        self.l
            .iter()
            .chain(self.r.iter())
            .fold(0.0f32, |a, &b| a.max(b.abs()))
    }

    fn normalize(&mut self, target: f32) {
        let peak = self.peak();
        if peak <= 1e-8 {
            return;
        }
        let gain = target / peak;
        for s in self.l.iter_mut().chain(self.r.iter_mut()) {
            *s = soft_clip(*s * gain * 1.12) / soft_clip(1.12);
        }
    }
}

fn soft_clip(x: f32) -> f32 {
    x.tanh()
}

fn midi(note: f32) -> f32 {
    440.0 * 2.0f32.powf((note - 69.0) / 12.0)
}

fn env_adsr(t: f32, dur: f32, attack: f32, release: f32) -> f32 {
    if t < 0.0 || t > dur {
        return 0.0;
    }
    let a = (t / attack.max(0.0001)).clamp(0.0, 1.0);
    let r = ((dur - t) / release.max(0.0001)).clamp(0.0, 1.0);
    a.min(r)
}

fn bell(mix: &mut Mix, start: f32, freq: f32, dur: f32, gain: f32, pan: f32, brightness: f32) {
    let start_i = (start * SR as f32) as isize;
    let n = (dur * SR as f32) as isize;
    if n <= 0 {
        return;
    }
    let partials = [
        (1.0, 1.0, 2.8),
        (2.002, 0.42, 3.6),
        (3.008, 0.22, 4.8),
        (4.18, 0.12 * brightness, 6.2),
        (5.43, 0.07 * brightness, 7.6),
        (7.13, 0.035 * brightness, 9.2),
    ];
    let attack = 0.004;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        if t > dur {
            break;
        }
        let atk = (t / attack).min(1.0);
        let mut s = 0.0;
        let bend = 1.0 + 0.0025 * (-t * 2.0).exp();
        for (ratio, amp, decay) in partials {
            let e = (-t * decay).exp();
            s += (std::f32::consts::TAU * freq * ratio * bend * t).sin() * amp * e;
        }
        // Little shimmer attack for sparkle.
        s += (std::f32::consts::TAU * freq * 8.04 * t).sin() * 0.04 * (-t * 18.0).exp();
        s *= atk * gain;
        mix.add(
            start_i + i as isize,
            s * (1.0 - pan.max(0.0) * 0.25),
            s * (1.0 + pan.min(0.0) * 0.25),
        );
    }
}

fn pad(mix: &mut Mix, start: f32, freq: f32, dur: f32, gain: f32, pan: f32, brightness: f32) {
    let start_i = (start * SR as f32) as isize;
    let n = (dur * SR as f32) as isize;
    let attack = 0.55_f32.min(dur * 0.25);
    let release = 1.7_f32.min(dur * 0.35);
    let p = pan.clamp(-0.8, 0.8);
    let p2 = -p * 0.7;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        let e = env_adsr(t, dur, attack, release);
        if e <= 0.0 {
            continue;
        }
        let vib = 1.0 + 0.0018 * (std::f32::consts::TAU * 0.13 * t).sin();
        let mut s = 0.0;
        for h in 1..=7 {
            let amp = 1.0 / (h as f32).powf(1.55);
            let roll = if h > 3 {
                (brightness * 0.7).clamp(0.1, 1.0)
            } else {
                1.0
            };
            let detune = 1.0 + (h as f32 * 0.0007);
            s += (std::f32::consts::TAU * freq * h as f32 * detune * vib * t).sin() * amp * roll;
        }
        // Warm second detuned voice for width.
        for h in 1..=4 {
            let amp = 1.0 / (h as f32).powf(1.9);
            s += (std::f32::consts::TAU * freq * h as f32 * 0.9987 * t + 0.6).sin() * amp * 0.45;
        }
        s *= e * gain;
        let left = s * ((1.0 - p) * 0.5).sqrt();
        let right = s * ((1.0 + p) * 0.5).sqrt();
        let left2 = s * ((1.0 - p2) * 0.5).sqrt() * 0.25;
        let right2 = s * ((1.0 + p2) * 0.5).sqrt() * 0.25;
        mix.add(start_i + i as isize, left + left2, right + right2);
    }
}

fn bass(mix: &mut Mix, start: f32, note: u8, dur: f32, gain: f32) {
    let f = midi(note as f32);
    let start_i = (start * SR as f32) as isize;
    let n = (dur * SR as f32) as isize;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        let e = (-t * 1.7).exp() * (1.0 - (-t * 700.0).exp());
        let s = ((std::f32::consts::TAU * f * t).sin()
            + (std::f32::consts::TAU * f * 2.0 * t).sin() * 0.18
            + (std::f32::consts::TAU * f * 3.0 * t).sin() * 0.05)
            * e
            * gain;
        mix.add(start_i + i as isize, s, s);
    }
}

fn kick(mix: &mut Mix, start: f32, gain: f32) {
    let start_i = (start * SR as f32) as isize;
    let dur = 0.32;
    let n = (dur * SR as f32) as isize;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        let e = (-t * 12.0).exp();
        let f = 44.0 + 72.0 * (-t * 28.0).exp();
        let s = (std::f32::consts::TAU * f * t).sin() * e * gain;
        mix.add(start_i + i as isize, s, s);
    }
}

fn shaker(mix: &mut Mix, start: f32, gain: f32, pan: f32, seed: u32) {
    let start_i = (start * SR as f32) as isize;
    let dur = 0.09;
    let n = (dur * SR as f32) as isize;
    let mut noise = Noise::new(seed);
    let mut lp = 0.0;
    let mut hp = 0.0;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        let white = noise.next();
        lp += (white - lp) * 0.42;
        hp = lp - hp * 0.04;
        let e = (-t * 42.0).exp() * (1.0 - (-t * 900.0).exp());
        let s = hp * e * gain;
        let ang = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        mix.add(start_i + i as isize, s * ang.cos(), s * ang.sin());
    }
}

fn noise_burst(
    mix: &mut Mix,
    start: f32,
    dur: f32,
    gain: f32,
    cutoff_start: f32,
    cutoff_end: f32,
    pan: f32,
    seed: u32,
) {
    let start_i = (start * SR as f32) as isize;
    let n = (dur * SR as f32) as isize;
    let mut noise = Noise::new(seed);
    let mut lp = 0.0;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        let u = (t / dur).clamp(0.0, 1.0);
        let cutoff = cutoff_start + (cutoff_end - cutoff_start) * u;
        let alpha = (cutoff / SR as f32 * std::f32::consts::TAU).clamp(0.001, 0.9);
        lp += (noise.next() - lp) * alpha;
        let e = (1.0 - u).powf(2.0) * (1.0 - (-t * 120.0).exp());
        let s = lp * e * gain;
        let ang = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        mix.add(start_i + i as isize, s * ang.cos(), s * ang.sin());
    }
}

fn stereo_delay(mix: &mut Mix, mix_level: f32, circular: bool) {
    let taps = [
        (0.0317, 0.20, -0.4),
        (0.0473, 0.15, 0.3),
        (0.0719, 0.10, -0.2),
        (0.1031, 0.07, 0.5),
        (0.1477, 0.04, -0.6),
    ];
    let dry_l = mix.l.clone();
    let dry_r = mix.r.clone();
    let n = mix.len() as isize;
    for (delay, gain, pan) in taps {
        let off = (delay * SR as f32) as isize;
        let (gl, gr) = {
            let a = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
            (a.cos(), a.sin())
        };
        for i in 0..n {
            let src = if circular {
                (i - off).rem_euclid(n)
            } else {
                i - off
            };
            if src < 0 || src >= n {
                continue;
            }
            let l = dry_l[src as usize];
            let r = dry_r[src as usize];
            let mono = (l + r) * 0.5;
            mix.l[i as usize] += (mono * gl + r * 0.12) * gain * mix_level;
            mix.r[i as usize] += (mono * gr + l * 0.12) * gain * mix_level;
        }
    }
}

struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed | 1)
    }
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn sfx_click() -> Mix {
    let mut m = Mix::new(0.16, false);
    bell(&mut m, 0.0, 1400.0, 0.09, 0.16, 0.0, 0.2);
    bell(&mut m, 0.012, 2100.0, 0.06, 0.08, 0.15, 0.3);
    stereo_delay(&mut m, 0.15, false);
    m.normalize(0.55);
    m
}

fn sfx_hover() -> Mix {
    let mut m = Mix::new(0.10, false);
    bell(&mut m, 0.0, 2350.0, 0.05, 0.06, 0.1, 0.4);
    m.normalize(0.35);
    m
}

fn sfx_select() -> Mix {
    let mut m = Mix::new(0.28, false);
    bell(&mut m, 0.0, 1174.66, 0.16, 0.18, 0.05, 0.7);
    bell(&mut m, 0.035, 1760.0, 0.18, 0.11, -0.1, 0.9);
    stereo_delay(&mut m, 0.18, false);
    m.normalize(0.52);
    m
}

fn sfx_swap() -> Mix {
    let mut m = Mix::new(0.30, false);
    noise_burst(&mut m, 0.0, 0.20, 0.13, 320.0, 2400.0, 0.0, 17);
    bell(&mut m, 0.04, 520.0, 0.10, 0.05, 0.0, 0.4);
    stereo_delay(&mut m, 0.16, false);
    m.normalize(0.42);
    m
}

fn sfx_invalid() -> Mix {
    let mut m = Mix::new(0.32, false);
    let start = 0isize;
    for i in 0..(0.22 * SR as f32) as isize {
        let t = i as f32 / SR as f32;
        let e = (-t * 19.0).exp();
        let f = 120.0 - 40.0 * (t / 0.22);
        let s = (std::f32::consts::TAU * f * t).sin() * e * 0.22;
        m.add(start + i, s, s);
    }
    noise_burst(&mut m, 0.0, 0.08, 0.05, 900.0, 300.0, 0.0, 33);
    m.normalize(0.35);
    m
}

fn sfx_hint() -> Mix {
    let mut m = Mix::new(0.65, false);
    bell(&mut m, 0.0, 1046.5, 0.42, 0.14, -0.2, 0.7);
    bell(&mut m, 0.115, 1567.98, 0.48, 0.10, 0.2, 0.9);
    stereo_delay(&mut m, 0.20, false);
    m.normalize(0.45);
    m
}

fn sfx_match(which: usize) -> Mix {
    let notes = [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5, 1318.5];
    let f = notes[which % notes.len()];
    let mut m = Mix::new(1.35, false);
    bell(&mut m, 0.0, f, 1.20, 0.22, -0.12, 0.85);
    bell(&mut m, 0.0, f * 2.001, 0.75, 0.07, 0.18, 1.0);
    bell(&mut m, 0.018, f * 3.0, 0.45, 0.025, 0.0, 1.0);
    stereo_delay(&mut m, 0.26, false);
    m.normalize(0.52);
    m
}

fn sfx_cascade() -> Mix {
    let mut m = Mix::new(0.8, false);
    for (i, note) in [1046.5, 1318.5, 1567.98, 2093.0].iter().enumerate() {
        bell(
            &mut m,
            i as f32 * 0.045,
            *note,
            0.6,
            0.08,
            (i as f32 - 1.5) * 0.2,
            1.0,
        );
    }
    stereo_delay(&mut m, 0.22, false);
    m.normalize(0.38);
    m
}

fn sfx_flame() -> Mix {
    let mut m = Mix::new(1.5, false);
    noise_burst(&mut m, 0.0, 0.7, 0.35, 260.0, 90.0, 0.0, 44);
    // Low impact.
    for i in 0..(0.6 * SR as f32) as isize {
        let t = i as f32 / SR as f32;
        let e = (-t * 6.0).exp();
        let f = 70.0 * (-t * 2.4).exp() + 28.0;
        let s = (std::f32::consts::TAU * f * t).sin() * e * 0.36;
        m.add(i, s, s);
    }
    let mut n = Noise::new(912);
    for _ in 0..14 {
        let t = n.next() * 0.55 + 0.03;
        noise_burst(
            &mut m,
            t.abs(),
            0.05,
            0.12,
            2600.0,
            900.0,
            n.next() * 0.6,
            n.0,
        );
    }
    bell(&mut m, 0.0, 392.0, 0.9, 0.06, 0.0, 0.3);
    stereo_delay(&mut m, 0.22, false);
    m.normalize(0.72);
    m
}

fn sfx_star() -> Mix {
    let mut m = Mix::new(1.5, false);
    let notes = [523.25, 659.25, 783.99, 1046.5, 1318.5, 1567.98, 2093.0];
    for (i, n) in notes.iter().enumerate() {
        bell(
            &mut m,
            0.025 * i as f32,
            *n,
            0.9,
            0.09,
            (i as f32 / 6.0 - 0.5) * 0.7,
            1.0,
        );
    }
    noise_burst(&mut m, 0.0, 0.45, 0.10, 900.0, 5200.0, 0.0, 71);
    stereo_delay(&mut m, 0.28, false);
    m.normalize(0.58);
    m
}

fn sfx_hyper() -> Mix {
    let mut m = Mix::new(1.8, false);
    let notes = [
        523.25, 659.25, 783.99, 1046.5, 1318.5, 1567.98, 2093.0, 2637.0,
    ];
    for (i, n) in notes.iter().enumerate() {
        bell(
            &mut m,
            0.035 * i as f32,
            *n,
            1.2,
            0.075,
            (i as f32 / 7.0 - 0.5) * 0.9,
            1.0,
        );
    }
    noise_burst(&mut m, 0.0, 0.9, 0.10, 700.0, 7000.0, 0.0, 121);
    // Airy major chord.
    for (i, n) in [523.25, 659.25, 783.99, 1046.5].iter().enumerate() {
        pad(&mut m, 0.12, *n, 1.35, 0.022, (i as f32 - 1.5) * 0.25, 0.6);
    }
    stereo_delay(&mut m, 0.30, false);
    m.normalize(0.68);
    m
}

fn sfx_levelup() -> Mix {
    let mut m = Mix::new(2.8, false);
    let arp = [523.25, 659.25, 783.99, 1046.5, 1318.5];
    for (i, n) in arp.iter().enumerate() {
        bell(
            &mut m,
            i as f32 * 0.09,
            *n,
            1.5,
            0.11,
            (i as f32 / 4.0 - 0.5) * 0.6,
            1.0,
        );
    }
    for (i, n) in [261.63, 329.63, 392.0, 523.25].iter().enumerate() {
        pad(&mut m, 0.12, *n, 2.2, 0.022, (i as f32 - 1.5) * 0.3, 0.5);
    }
    noise_burst(&mut m, 0.0, 0.6, 0.06, 1200.0, 8000.0, 0.0, 181);
    stereo_delay(&mut m, 0.30, false);
    m.normalize(0.60);
    m
}

fn sfx_gameover() -> Mix {
    let mut m = Mix::new(3.6, false);
    let notes = [392.0, 349.23, 329.63, 261.63];
    for (i, n) in notes.iter().enumerate() {
        pad(
            &mut m,
            i as f32 * 0.45,
            *n,
            2.0,
            0.035,
            (i as f32 - 1.5) * 0.3,
            0.35,
        );
        bell(&mut m, i as f32 * 0.45, *n * 2.0, 1.7, 0.06, 0.0, 0.6);
    }
    bass(&mut m, 0.0, 36, 2.6, 0.07);
    stereo_delay(&mut m, 0.30, false);
    m.normalize(0.58);
    m
}

fn sfx_clock() -> Mix {
    let mut m = Mix::new(1.4, false);
    for i in 0..3 {
        noise_burst(
            &mut m,
            i as f32 * 0.095,
            0.025,
            0.07,
            4200.0,
            3400.0,
            0.0,
            55 + i,
        );
    }
    bell(&mut m, 0.0, 1318.5, 0.9, 0.12, 0.0, 1.0);
    bell(&mut m, 0.13, 1760.0, 1.0, 0.09, 0.15, 1.0);
    bell(&mut m, 0.24, 2637.0, 0.7, 0.05, -0.1, 1.0);
    stereo_delay(&mut m, 0.25, false);
    m.normalize(0.55);
    m
}

fn sfx_tick() -> Mix {
    let mut m = Mix::new(0.12, false);
    noise_burst(&mut m, 0.0, 0.025, 0.13, 3800.0, 2600.0, 0.0, 303);
    bell(&mut m, 0.0, 2200.0, 0.05, 0.05, 0.0, 0.7);
    m.normalize(0.35);
    m
}

fn sfx_shuffle() -> Mix {
    let mut m = Mix::new(1.2, false);
    noise_burst(&mut m, 0.0, 0.8, 0.16, 280.0, 2600.0, 0.0, 909);
    for i in 0..6 {
        bell(
            &mut m,
            0.06 * i as f32,
            880.0 * (1.0 + i as f32 * 0.14),
            0.5,
            0.05,
            (i as f32 - 2.5) * 0.15,
            1.0,
        );
    }
    stereo_delay(&mut m, 0.24, false);
    m.normalize(0.52);
    m
}

fn sfx_land(variant: usize) -> Mix {
    // Two quick glass touches, like two jewels settling against each other.
    let mut m = Mix::new(0.24, false);
    let base = [2460.0, 2670.0, 2290.0][variant.min(2)];
    for strike in 0..2 {
        let delay = strike as f32 * (0.048 + variant as f32 * 0.004);
        let gain = if strike == 0 { 1.0 } else { 0.58 };
        let pan = if strike == 0 { -0.22 } else { 0.28 };
        let modes = [(1.0, 1.0, 72.0), (1.51, 0.46, 95.0), (2.16, 0.22, 124.0)];
        let n = ((0.17 + delay) * SR as f32) as isize;
        let (gl, gr) = {
            let a = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
            (a.cos(), a.sin())
        };
        for (ratio, amp, decay) in modes {
            let freq = base * ratio * (1.0 + variant as f32 * 0.003 + strike as f32 * 0.006);
            for i in 0..n {
                let t = i as f32 / SR as f32;
                let local = t - delay;
                if local < 0.0 {
                    continue;
                }
                let attack = (local / 0.0015).min(1.0);
                let s = (std::f32::consts::TAU * freq * local).sin()
                    * (-local * decay).exp()
                    * amp
                    * gain
                    * attack
                    * 0.16;
                m.add(i, s * gl, s * gr);
            }
        }
        noise_burst(
            &mut m,
            delay,
            0.010,
            0.028 * gain,
            8000.0,
            3800.0,
            pan * 0.5,
            731 + variant as u32 * 17 + strike as u32,
        );
    }
    m.normalize(0.34);
    m
}

fn sfx_start() -> Mix {
    let mut m = Mix::new(1.7, false);
    noise_burst(&mut m, 0.0, 0.8, 0.10, 300.0, 4000.0, 0.0, 505);
    for (i, n) in [523.25, 659.25, 783.99, 1046.5].iter().enumerate() {
        bell(
            &mut m,
            0.10 + i as f32 * 0.06,
            *n,
            1.2,
            0.09,
            -0.2 + i as f32 * 0.13,
            1.0,
        );
    }
    pad(&mut m, 0.1, 261.63, 1.4, 0.025, 0.0, 0.5);
    stereo_delay(&mut m, 0.27, false);
    m.normalize(0.60);
    m
}

// ---------------------------------------------------------------------------
// Music
// ---------------------------------------------------------------------------

const BPM: f32 = 72.0;
const BEAT: f32 = 60.0 / BPM;
const BAR: f32 = BEAT * 4.0;
const BARS: usize = 16;

struct Chord {
    notes: [u8; 5],
    root: u8,
}

const CHORDS: [Chord; 4] = [
    Chord {
        notes: [48, 52, 55, 59, 62], // Cmaj9
        root: 36,
    },
    Chord {
        notes: [45, 48, 52, 55, 59], // Am9
        root: 33,
    },
    Chord {
        notes: [41, 45, 48, 52, 55], // Fmaj9
        root: 29,
    },
    Chord {
        notes: [43, 47, 50, 52, 57], // G6/9
        root: 31,
    },
];

fn render_menu_music() -> Mix {
    let loop_len = BAR * BARS as f32;
    let mut m = Mix::new(loop_len, true);
    let mut noise = Noise::new(0xC0FFEE);
    for bar in 0..BARS {
        let chord = &CHORDS[bar % 4];
        let t0 = bar as f32 * BAR;
        for (i, n) in chord.notes.iter().enumerate() {
            pad(
                &mut m,
                t0,
                midi(*n as f32),
                BAR * 1.35,
                0.021,
                (i as f32 - 2.0) * 0.18,
                0.55,
            );
        }
        pad(
            &mut m,
            t0,
            midi(chord.notes[0] as f32 - 12.0),
            BAR * 1.25,
            0.016,
            0.0,
            0.3,
        );
        bass(&mut m, t0, chord.root, 1.8, 0.045);

        // Sparse, bell-like arpeggio.
        let pattern = match bar % 4 {
            0 => [0usize, 2, 1, 3, 2, 4],
            1 => [2, 1, 3, 2, 4, 3],
            2 => [1, 3, 2, 4, 3, 1],
            _ => [3, 2, 4, 3, 1, 2],
        };
        for step in 0..6 {
            if (bar + step) % 3 == 2 {
                continue;
            }
            let note = chord.notes[pattern[step] % 5] as f32 + 24.0;
            let t = t0 + step as f32 * BEAT * 0.75 + BEAT * 0.25;
            bell(
                &mut m,
                t,
                midi(note),
                1.4,
                0.016,
                (step as f32 - 2.5) * 0.10,
                0.7,
            );
            if noise.next() > 0.55 {
                bell(&mut m, t + 0.10, midi(note + 12.0), 1.1, 0.006, -0.3, 1.0);
            }
        }

        // High airy shimmer every other bar.
        if bar % 2 == 1 {
            let note = chord.notes[4] as f32 + 36.0;
            bell(&mut m, t0 + 2.5 * BEAT, midi(note), 2.2, 0.012, 0.35, 1.0);
        }
    }
    // Soft air bed.
    let mut air_noise = Noise::new(777);
    let mut lp = 0.0;
    for i in 0..m.len() {
        let t = i as f32 / SR as f32;
        let white = air_noise.next();
        lp += (white - lp) * 0.008;
        let breathe = 0.6 + 0.4 * (std::f32::consts::TAU * t / (BAR * 8.0)).sin();
        let s = lp * 0.05 * breathe;
        m.l[i] += s;
        m.r[i] += s;
    }
    stereo_delay(&mut m, 0.40, true);
    m.normalize(0.64);
    m
}

fn render_game_music() -> Mix {
    let loop_len = BAR * BARS as f32;
    let mut m = Mix::new(loop_len, true);
    let mut noise = Noise::new(0x51A7);
    for bar in 0..BARS {
        let chord = &CHORDS[bar % 4];
        let t0 = bar as f32 * BAR;
        for (i, n) in chord.notes.iter().enumerate() {
            pad(
                &mut m,
                t0,
                midi(*n as f32),
                BAR * 1.15,
                0.017,
                (i as f32 - 2.0) * 0.20,
                0.72,
            );
        }
        pad(
            &mut m,
            t0,
            midi(chord.notes[0] as f32 - 12.0),
            BAR * 1.1,
            0.013,
            0.0,
            0.3,
        );
        bass(&mut m, t0, chord.root, 1.5, 0.050);
        bass(&mut m, t0 + BEAT * 2.5, chord.root + 7, 1.0, 0.032);
        kick(&mut m, t0, 0.09);
        kick(&mut m, t0 + BEAT * 2.0, 0.07);

        for step in 0..8 {
            let t = t0 + step as f32 * BEAT * 0.5;
            shaker(
                &mut m,
                t,
                if step % 2 == 0 { 0.020 } else { 0.014 },
                0.5,
                noise.0,
            );
            noise.next();
        }

        let pattern = match bar % 4 {
            0 => [0usize, 2, 1, 3, 4, 2, 3, 1],
            1 => [1, 3, 2, 4, 3, 1, 2, 4],
            2 => [2, 4, 3, 1, 2, 3, 1, 4],
            _ => [3, 1, 4, 2, 1, 2, 4, 3],
        };
        for step in 0..8 {
            if (bar * 8 + step) % 7 == 3 {
                continue;
            }
            let note = chord.notes[(pattern[step] + bar) % 5] as f32
                + if step % 4 == 3 { 24.0 } else { 12.0 };
            let t = t0 + step as f32 * BEAT * 0.5;
            bell(
                &mut m,
                t,
                midi(note),
                0.85,
                0.012,
                (step as f32 - 3.5) * 0.10,
                0.55,
            );
        }

        // Gentle lead motif on alternating 4-bar phrases.
        if bar % 8 >= 4 {
            let motif = [72.0f32, 76.0, 79.0, 74.0, 72.0, 71.0];
            for (i, n) in motif.iter().enumerate() {
                let t = t0 + i as f32 * BEAT * 0.5 + BEAT * 0.5;
                let f = midi(*n + chord.notes[0] as f32 - 48.0);
                bell(&mut m, t, f, 1.1, 0.009, 0.15, 0.7);
            }
        }
    }
    stereo_delay(&mut m, 0.30, true);
    m.normalize(0.60);
    m
}

fn write_wav(path: &Path, mix: &Mix) {
    let n = mix.len();
    let data_len = (n * 4) as u32;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&SR.to_le_bytes());
    bytes.extend_from_slice(&(SR * 4).to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    let mut dither = Noise::new(0x1234_5678);
    for i in 0..n {
        let l = (mix.l[i].clamp(-1.0, 1.0) * 32767.0 + dither.next() * 0.4) as i16;
        let r = (mix.r[i].clamp(-1.0, 1.0) * 32767.0 + dither.next() * 0.4) as i16;
        bytes.extend_from_slice(&l.to_le_bytes());
        bytes.extend_from_slice(&r.to_le_bytes());
    }
    if let Err(err) = fs::write(path, bytes) {
        eprintln!("failed to write {}: {err}", path.display());
    }
}
