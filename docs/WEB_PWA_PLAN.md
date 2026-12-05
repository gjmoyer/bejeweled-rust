# Web / PWA Port Plan

**Status:** Proposed. Nothing in this document is implemented yet.

**Goal:** publish Bejeweled Rust as a touch-playable WebAssembly game that runs from a
GitHub Pages URL on iPhone and iPad, with no Apple account, native signing, TestFlight, or
App Store review.

- Expected URL: `https://gjmoyer.github.io/bejeweled-rust/`
- Primary target: modern iOS Safari in landscape
- Secondary target: iPad Safari and Android Chrome
- Distribution: GitHub Pages + installable PWA
- Native iOS remains out of scope for this phase

---

## 1. Why a PWA

A native iOS install requires code signing and an Apple ID/developer account. A PWA can be
opened directly in Safari and optionally added to the Home Screen. This is the only route
that lets other iPhone users play the game without any Apple account or seven-day
re-signing.

The trade-off is that the game must become a browser application: touch input, web audio,
browser storage, and a WASM-compatible asset/build pipeline are required.

---

## 2. Current blockers

These desktop assumptions need to be isolated or replaced:

| Area | Current state | Web requirement |
| --- | --- | --- |
| Build target | macOS binary | `wasm32-unknown-unknown` release build |
| Platform | Bevy `winit` desktop window | Bevy WebGL2/wasm canvas |
| Input | Mouse and keyboard only | Single-touch tap/drag + touch UI |
| Assets | Absolute path from desktop executable | Relative `/assets` under the site |
| Save data | `~/Library/Application Support` files | `localStorage` |
| Audio generation | Writes WAV files to `assets/` at launch | Pre-generated assets only; no filesystem |
| Audio startup | Music starts immediately | Music starts after a user gesture |
| Window | Resizable 1600×1000 window | Full-viewport canvas |
| Layout | Desktop mouse targets | Touch targets, safe areas, landscape lock |
| iOS | No project/signing | Safari + PWA manifest/service worker |

Relevant code:

- `src/lib.rs` — `assets_dir()`, CLI parsing, audio preparation
- `src/app.rs` — window setup, `save_path()`, mouse input, cursor icon, focus pause
- `src/hud.rs` — pointer hit-testing for menu/HUD buttons
- `src/audio.rs` — runtime WAV synthesis and filesystem writes
- `src/board.rs` and the game rules — unchanged and fully reusable

---

## 3. Technical approach

### 3.1 Platform abstraction

Introduce a small platform layer, conditionally compiled with `cfg(target_arch = "wasm32")`:

```text
src/platform/
  mod.rs
  assets.rs      desktop vs web asset root
  storage.rs     file vs localStorage saves
  pointer.rs     unified mouse/touch state
  audio.rs       web unlock/start policy
  window.rs      canvas sizing, orientation and safe-area helpers
```

Desktop behavior must remain unchanged. Web behavior is selected only for the wasm target.

### 3.2 Unified pointer input

Replace direct `MouseButton` / `Window::cursor_position()` reads with a `PointerState` resource:

```rust
struct PointerState {
    screen: Option<Vec2>,
    world: Option<Vec2>,
    pressed: bool,
    just_pressed: bool,
    just_released: bool,
    primary_touch: Option<u64>,
    drag_origin: Option<Pos>,
    drag_target: Option<Pos>,
}
```

- Mouse input feeds the same state on desktop.
- The first active touch feeds it on iOS.
- Touch cancel and focus loss clear the state.
- UI buttons and board cells both use the same resource.
- Keep the existing click/drag rules (tap-select, tap-neighbor, swipe-to-adjacent) and reuse
  the current half-cell-safe `cell_at()` mapping.

Browser requirements:

- `touch-action: none` on the canvas so swipes do not scroll or trigger Safari navigation.
- Prevent long-press context menus and double-tap zoom.
- Optional haptic feedback is not available in Safari PWAs; visual touch feedback remains.

### 3.3 Touch UI

- All current clickable rectangles work through `PointerState`; no separate mobile UI.
- Targets must be at least 44×44 CSS points.
- Add a visible touch highlight/ripple for buttons and gems.
- Add a portrait-mode “Rotate your device” overlay; the game is landscape-first.
- Respect safe-area insets so HUD controls do not sit under the notch or home indicator.
- Pause automatically when the PWA loses visibility, as desktop does on focus loss.

### 3.4 Save data

- Desktop: keep the existing Application Support text file.
- Web: store the same key/value payload in
  `localStorage["bejeweled-rust-save-v1"]`.
- Save on game over, pause, mute toggle, and menu return; load once at startup.
- Handle Safari storage eviction and private browsing errors gracefully (scores simply do
  not persist).
- Do not use IndexedDB for this small payload.

### 3.5 Assets

- The site serves `assets/` next to `index.html`; `AssetPlugin.file_path` must use the web
  relative root rather than the desktop manifest path.
- `audio::prepare_assets()` becomes a no-op on wasm. All WAV/OGG files and fonts must be
  committed and copied into the web build.
- Keep procedural art generation for the first version. Measure startup time on an iPhone;
  if texture painting costs more than ~1.5s, add an offline “bake art” step that exports
  PNG/WebP textures into the web asset folder.
- Cache static assets in the service worker.

### 3.6 Audio

The existing sounds and music are original and already generated; no runtime TTS is needed.

Web audio needs:

1. **Format:** add Bevy’s `vorbis` feature and ship OGG versions of music, voice and SFX.
   Convert from the WAV masters with ffmpeg at build time.
2. **Payload:** target roughly:
   - music: 2 × 0.6–0.9 MB OGG
   - announcer: ~1.0 MB OGG
   - SFX: < 1 MB OGG
   - fonts: ~1.4 MB
3. **Autoplay policy:** do not start music on page load. On the first pointer/touch event,
   resume the audio context and fade in the appropriate track. All later scene changes reuse
   the normal crossfade system.
4. **Lazy loading:** load critical SFX and menu music first; defer the full game music and
   announcer bank until after the menu is interactive if startup transfer is too large.
5. **Ducking:** keep the existing music-duck-under-announcer behavior.

### 3.7 WebAssembly build

- Add the target: `rustup target add wasm32-unknown-unknown`
- Add Bevy’s `webgl2` feature and disable unsupported desktop-only features where practical.
- Pin `wasm-bindgen-cli` to the version required by the Bevy/wasm-bindgen dependency graph.
- Build with:

```sh
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/bejeweled_rs.wasm \
  --out-dir web-dist --target web --no-typescript
wasm-opt -Oz web-dist/bejeweled_rs_bg.wasm -o web-dist/bejeweled_rs_bg.wasm
```

- Copy fonts, audio, screenshots, and the app icon into `web-dist/assets/`.
- Serve through `trunk serve` during development, or a plain static server.
- Keep `web-dist/` out of git with a `.gitignore` entry.

### 3.8 PWA shell

Files:

```text
web/
  index.html
  styles.css
  manifest.webmanifest
  service-worker.js
  icons/icon-192.png
  icons/icon-512.png
  icons/icon-maskable-512.png
```

Manifest:

```json
{
  "name": "Bejeweled — Rust Edition",
  "short_name": "Bejeweled Rust",
  "display": "fullscreen",
  "orientation": "landscape",
  "background_color": "#050817",
  "theme_color": "#050817",
  "start_url": "./",
  "icons": [
    { "src": "icons/icon-192.png", "sizes": "192x192", "type": "image/png" },
    { "src": "icons/icon-512.png", "sizes": "512x512", "type": "image/png" },
    { "src": "icons/icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" }
  ]
}
```

HTML requirements:

- `viewport-fit=cover` and `touch-action: none`
- `apple-mobile-web-app-capable`
- `apple-mobile-web-app-status-bar-style=black-translucent`
- `apple-touch-icon`
- full-viewport canvas with no scrollbars
- a portrait rotate overlay

Service worker:

- Cache-first for hashed/static game assets and audio.
- Versioned cache name (`bejeweled-rust-v1`).
- Cache the shell for offline play after the first successful load.
- Clean old caches on activation.
- Show an “Update available” refresh prompt when a new version is detected.

---

## 4. Performance targets

These are budgets, not guarantees; validate on a physical iPhone before launch.

| Metric | Target |
| --- | --- |
| Interactive menu on modern iPhone | ≤ 4 s on a good connection |
| First meaningful paint | ≤ 2 s |
| Initial gzipped transfer | ≤ 15 MB |
| Total transfer after audio caching | ≤ 30 MB |
| Gameplay frame rate | 60 fps target, never below 30 fps |
| Input-to-selection latency | one frame |
| Memory peak | stay below Safari’s tab limit; test on older devices |
| Audio start | after first touch, with no error dialogs |

Mobile quality fallback if needed:

- Reduce MSAA from 4× to 2× or off.
- Lower bloom resolution/intensity.
- Reduce particle counts and flame ring layers.
- Disable expensive background animation on low-power mode.
- Keep the same 1600×1000 world layout; the existing camera cover-scaling handles
  landscape aspect ratios without pixel coordinates changing.

---

## 5. Deployment

GitHub Actions workflow (`.github/workflows/pages.yml`):

1. Checkout.
2. Install Rust wasm target, `wasm-bindgen-cli`, `wasm-opt`, and ffmpeg.
3. Build the wasm release.
4. Convert audio masters to OGG (or use checked-in web OGG files).
5. Run `wasm-bindgen` and `wasm-opt`.
6. Copy `web/`, `assets/`, and generated wasm/JS into a deploy directory.
7. Upload the Pages artifact and deploy via `actions/deploy-pages`.

The public URL is:

```text
https://gjmoyer.github.io/bejeweled-rust/
```

No Apple credentials or secrets are needed. GitHub Pages provides HTTPS, which is required
for service workers and PWA installation.

---

## 6. Phases

### Phase 0 — Web assembly spike (0.5 day)

- Add `wasm32-unknown-unknown`, `webgl2`, `vorbis`.
- Get a minimal Bevy window rendering the game background on a local static server.
- Verify iOS Simulator Safari loads it.
- Decision point: does Bevy 0.15 audio work in Safari, or does it need a custom web-audio
  bridge?

**Exit:** a public local URL renders a Bevy scene on an iPhone simulator.

### Phase 1 — Platform and touch (1–1.5 days)

- Add `platform/` modules.
- Unified `PointerState`; migrate board input and HUD hit testing.
- Touch tap/drag swaps, menu taps, pause/resume.
- localStorage saves.
- Web asset root and wasm-safe no-op audio preparation.
- CSS touch/scroll/zoom suppression.
- Landscape rotate overlay and safe areas.

**Exit:** a full game can be played end-to-end on an iPhone with touch, including menu,
pause, game over and high-score persistence.

### Phase 2 — Audio and assets (1 day)

- OGG compression pipeline and Bevy `vorbis`.
- Audio unlock on first touch; correct music track transitions.
- Lazy loading/deferred announcer and game music.
- Verify SFX, music, ducking and mute on iOS.
- Measure transfer size and startup time; add a pre-baked art step if needed.
- Mobile quality tiers if frame rate is weak.

**Exit:** audio works on a physical iPhone and initial load meets the budget.

### Phase 3 — PWA and deploy (0.5 day)

- Manifest, icons, service worker, installability.
- Offline-after-first-load behavior.
- GitHub Pages workflow.
- Cache versioning and update flow.

**Exit:** the public Pages URL loads, installs to the Home Screen, and works offline after
first load.

### Phase 4 — Device QA (0.5–1 day)

- iPhone Safari, iPad Safari, Android Chrome, desktop Chrome/Safari.
- Landscape and rotation, notch/home indicator.
- Slow 3G/4G, offline, storage denied, audio blocked until interaction.
- Long session (10+ minutes), memory and thermal behavior.
- Final README/deployment notes and screenshots from the web build.

**Exit:** acceptance criteria below pass.

---

## 7. Acceptance criteria

- [ ] Opens at the GitHub Pages URL in iOS Safari without an Apple account.
- [ ] Add to Home Screen launches fullscreen in landscape.
- [ ] Menu, mode selection, touch swap, hint, pause, restart and game over all work.
- [ ] Swipe-to-swap and tap-then-tap-to-swap both work through `PointerState`.
- [ ] Touch targets are at least 44 points and do not sit under the notch.
- [ ] Audio starts after the first touch; music, voice, SFX and mute work.
- [ ] High scores survive a page reload via localStorage.
- [ ] Offline play works after a first complete load.
- [ ] No horizontal scrolling, pinch zoom, text selection or accidental Safari back gesture.
- [ ] Stable 30+ fps on a modern iPhone during a cascade; 60 fps preferred.
- [ ] Update flow invalidates the old service-worker cache cleanly.
- [ ] Desktop native build and its tests remain unchanged.

---

## 8. Risks and mitigations

| Risk | Mitigation |
| --- | --- |
| Large WASM/audio download | OGG compression, lazy audio, brotli/gzip, wasm-opt, reduce Bevy features |
| iOS Safari memory pressure | test on older iPhone/iPad; cap particles/audio buffers; quality tier |
| Autoplay audio blocking | resume audio on first touch; menu buttons count as a gesture |
| Touch input conflicting with Safari gestures | `touch-action:none`, prevent context menu, pointer capture |
| PWA storage eviction | gracefully reset saves; document Home Screen install |
| Service worker stale assets | versioned caches and update prompt |
| 1600×1000 UI on narrow landscape | cover scaling, safe areas, test 19.5:9 and 4:3 |
| Bevy iOS/wasm audio incompatibility | spike first; fall back to a small web-sys/WebAudio bridge |
| Runtime texture generation slow on phones | pre-bake textures into PNG/WebP as an opt-in build step |
| Trademark/App Store concerns | this is a GitHub Pages fan project; no App Store submission in this phase |

---

## 9. Out of scope for the first web release

- Native iOS/Xcode/TestFlight/App Store builds
- Online multiplayer, accounts, cloud saves or leaderboards
- Game Center/Apple in-app purchases
- Push notifications
- Portrait gameplay layout
- Android Play Store packaging
- Native performance parity with the macOS release

---

## 10. Recommended first step

Do Phase 0 immediately. The result will answer the two highest-risk questions before
touch/layout work begins:

1. Does Bevy 0.15 render the game reliably in iOS Safari with WebGL2?
2. Does the Bevy audio backend play music and SFX after a touch gesture?

If both pass, the rest of the port is mechanical platform work. If either fails, choose a
web-audio bridge or a different renderer before investing in the PWA shell.
