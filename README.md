# Bejeweled — Rust Edition

A native, high-polish match-3 game inspired by Bejeweled 3, built from scratch in Rust with Bevy.
Every jewel, panel, particle, sound effect and music loop is generated procedurally — no PopCap
assets are used.

![Bejeweled — Rust Edition](screenshots/menu.png)

## What's inside

- **Three complete modes**
  - **Classic** — untimed level progression against a rising score goal.
  - **Lightning** — 60 seconds, cascading score, and Time Gems that buy extra seconds.
  - **Zen** — endless, pressure-free play with no game over. The jade endless panel
    replaces the level bar, and the board reshuffles whenever no moves remain.
- **Bejeweled-style power gems**
  - Match 4 → **Flame Gem** (3×3 detonation), wrapped in a living ring of fire.
  - L/T match of 5 → **Star Gem** (row + column clear).
  - Straight match of 5 → **Hypercube** (swap to erase an entire colour).
  - Lightning **Time Gems** (+6 seconds).
- **Cascades and chain reactions** with rising score multipliers, pitched chimes and
  screen shake.
- **Procedural presentation** — faceted jewels, golden filigree panels, drifting nebulae,
  HDR bloom, particles, shockwaves, pop-in transitions, score popups and animated UI.
- **Original audio** — two synthesized music loops and 26 sound effects, generated to WAV
  by the game's own little synthesizer. Fresh jewels drop in with a soft glass-on-glass
  clink, while big cascades and power gems get their own sound.
- **Cinematic announcer** — an occasional trailer-style voice rewards huge cascades, calls
  out power gems and Time Bonuses, announces level completion, shouts **“FIGHT!”** at the
  start of Lightning, warns with **“FINISH IT!”** at ten seconds, and closes out the game.
  Every line gets a low impact, a subtle sub-octave layer and hall reverb, and the music
  automatically ducks beneath it.
- **Level warp** — a swirling vortex pulls every jewel into its centre before the next board
  spins into place.
- **Polish** — hint system, valid-move detection and auto-shuffle, level ribbons, pause menu,
  game-over summary, persistent high scores, mute, keyboard and drag/click controls,
  automatic pause when the window loses focus, and a responsive 1600×1000 layout that scales
  cleanly to any window size.

## Screenshots

| Gameplay | Power gems |
| --- | --- |
| ![Classic gameplay](screenshots/gameplay.png) | ![Power gems](screenshots/power-gems.png) |

| Pause | Game over |
| --- | --- |
| ![Pause](screenshots/pause.png) | ![Game over](screenshots/gameover.png) |

Lightning mode, complete with Time Gems and a low-time warning:

![Lightning mode](screenshots/lightning.png)

Zen mode swaps the gold level chase for a calm jade endless panel:

![Zen mode](screenshots/zen.png)

### Level warp

Completing a level opens a swirling tunnel that pulls the old board in before the next one appears:

![Level warp](screenshots/level-warp.png)

## Run it

Requires a recent Rust toolchain (1.82+; tested with 1.98).

```sh
cargo run --release
# or
./run.sh
```

The first run generates the audio bank (a few seconds) and paints the textures in memory.
Subsequent launches are immediate. The window is resizable; the whole composition scales
while preserving its 16:10 framing.

A pre-built macOS app bundle can be created with:

```sh
./scripts/package_macos.sh
open "dist/Bejeweled Rust.app"
```

## Web / PWA

A no-Apple-account web/PWA port is planned so the game can be shared via a GitHub Pages
link and installed to an iPhone Home Screen. The full technical plan, asset budgets,
touch-input design, deployment workflow and acceptance criteria are in
[docs/WEB_PWA_PLAN.md](docs/WEB_PWA_PLAN.md).

## Controls

| Input | Action |
| --- | --- |
| Click a gem, then a neighbour | Swap |
| Drag from one gem to a neighbour | Swap |
| Arrow keys + Enter / Space | Keyboard play |
| `H` | Hint |
| `M` | Mute / unmute |
| `Esc` / `P` | Pause / resume |
| `R` | Restart (while paused or on game over) |

## How it works

- **Engine:** Bevy 0.15.3 with a deliberately lean feature set (2D sprites, text, audio,
  HDR post-processing). No external game framework helpers are used.
- **Rules:** `src/board.rs` is pure Rust with no Bevy dependencies. It handles run detection,
  L/T grouping, power-gem creation and chaining, hypercube swaps, gravity, hint finding,
  no-move detection and safe shuffling. Fourteen unit tests cover the tricky parts.
- **Presentation:** `src/app.rs` drives the state machine and game flow; `src/hud.rs` builds
  and updates the world-space interface; `src/fx.rs` owns tweens, particles and screen shake.
- **Art:** `src/art.rs` is a small software rasterizer. It paints every gem silhouette and
  facet, the board frame, wells, HUD panels, mode cards, buttons, badges, background and
  glows into Bevy images at startup.
- **Audio:** `src/audio.rs` synthesizes bells, pads, plucks, noise sweeps and a circular
  reverb/echo treatment, then writes stereo 16-bit WAVs. The music is rendered as a
  seamless 53.3-second loop with notes wrapped around the loop boundary. The announcer
  clips are generated separately with the Microsoft Edge neural voice
  `en-US-ChristopherNeural`, then run through a custom bass/sub layer, saturation,
  cinematic impact, convolution reverb and loudness treatment:
  `scripts/generate_voice.sh`. They are checked into `assets/audio`, so playing the game
  never requires network access, Python or ffmpeg.

## Save data

High scores and the mute setting live at:

```
~/Library/Application Support/BejeweledRust/save.txt
```

## Developer flags

Useful for demos and visual regression checks:

```sh
cargo run --release -- --mode lightning --demo --seed 7
cargo run --release -- --mode classic --showcase
cargo run --release -- --mode lightning --seconds 8
cargo run --release -- --no-auto-pause
cargo run --release -- --regen-audio
```

`--showcase` puts one of every power gem on the starting board. `--demo` auto-plays.
`--seconds` shortens Lightning for testing.

Audition every announcer line without launching the game:

```sh
for f in assets/audio/voice_*.wav; do afplay "$f"; done
```

## Tests

```sh
cargo test --lib
```

The suite checks stable board generation, run classification, Flame/Star/Hyper behaviour,
clock counting, gravity and shuffling.

## Credits

- Design inspiration: the Bejeweled series by PopCap Games and the browser version linked at
  <https://en.gameslol.net/bejeweled-3-68.html>. This is a non-commercial fan tribute; all
  code, textures, and audio in this repository are original and generated by the project.
- **Cinzel** and **Lato** fonts are licensed under the SIL Open Font License 1.1. Their
  license texts are included in `assets/fonts/`.
- The announcer clips were generated locally using the Microsoft Edge neural voice
  `en-US-ChristopherNeural`, then processed with a custom reverb impulse, sub-octave
  layer, saturation and impact designed for this project. The regeneration script is
  `scripts/generate_voice.sh` (requires `edge-tts`, ffmpeg and Python with numpy).

"Bejeweled" is a trademark of its respective owner. This project is not affiliated with or
endorsed by PopCap Games or Electronic Arts.

## License

This project is released under the [MIT License](LICENSE). The bundled Cinzel and Lato
fonts remain under the SIL Open Font License 1.1.
