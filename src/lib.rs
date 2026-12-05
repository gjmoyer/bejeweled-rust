pub mod app;
pub mod art;
pub mod audio;
pub mod board;
pub mod fx;
pub mod hud;
pub mod model;

use std::path::PathBuf;

use app::Launch;
use model::Mode;

/// Resolve the asset folder in both a cargo checkout and a bundled macOS app.
///
/// Bevy resolves its asset `file_path` against the executable directory, so this
/// function always returns an absolute path rather than relying on the cwd.
pub fn assets_dir() -> PathBuf {
    let absolute = |path: PathBuf| std::fs::canonicalize(&path).unwrap_or(path);

    if let Ok(explicit) = std::env::var("BEJEWELED_ASSETS") {
        return absolute(PathBuf::from(explicit));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [dir.join("assets"), dir.join("../Resources/assets")] {
                if candidate.is_dir() {
                    return absolute(candidate);
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("assets");
        if candidate.is_dir() {
            return absolute(candidate);
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    if manifest.is_dir() {
        return absolute(manifest);
    }
    absolute(PathBuf::from("assets"))
}

pub fn run() {
    let launch = parse_launch();
    audio::prepare_assets(launch.regen_audio);
    if launch.regen_audio {
        return;
    }
    app::run(launch).run();
}

fn parse_launch() -> Launch {
    let mut launch = Launch {
        seed: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0xA11CE),
        mode: None,
        demo: false,
        muted: false,
        regen_audio: false,
        showcase: false,
        lightning_seconds: None,
        no_auto_pause: false,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--seed" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    launch.seed = v.parse().unwrap_or(launch.seed);
                }
            }
            "--mode" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    launch.mode = match v.to_ascii_lowercase().as_str() {
                        "classic" => Some(Mode::Classic),
                        "lightning" => Some(Mode::Lightning),
                        "zen" => Some(Mode::Zen),
                        _ => None,
                    };
                }
            }
            "--demo" => launch.demo = true,
            "--muted" => launch.muted = true,
            "--regen-audio" => launch.regen_audio = true,
            "--showcase" => {
                launch.showcase = true;
                if launch.mode.is_none() {
                    launch.mode = Some(Mode::Classic);
                }
            }
            "--seconds" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    launch.lightning_seconds = v.parse().ok();
                }
            }
            "--no-auto-pause" => launch.no_auto_pause = true,
            "--help" | "-h" => {
                println!(
                    "Bejeweled — Rust Edition\n\n\
                     USAGE:\n  cargo run --release\n\n\
                     OPTIONS:\n\
                       --mode classic|lightning|zen   Skip the menu\n\
                       --demo                         Auto-play (handy for screenshots)\n\
                       --seed N                       Deterministic board sequence\n\
                       --muted                        Start with audio muted\n\
                       --regen-audio                  Rebuild procedural WAV assets\n\
                       --showcase                     Start with every power gem on the board\n\
                       --seconds N                    Lightning starting time (default 60)\n\
                       --no-auto-pause                Keep playing when the window loses focus\n"
                );
                std::process::exit(0);
            }
            _ => {}
        }
        i += 1;
    }
    if launch.demo && launch.mode.is_none() {
        launch.mode = Some(Mode::Classic);
    }
    launch
}
