# 🦀 Rustilizer — Desktop Audio Visualizer

<p align="center">
  <img src="assets/icon.png" width="160" height="160" alt="Rustilizer Pro Icon" style="border-radius: 36px; box-shadow: 0 20px 40px rgba(0,0,0,0.5);" />
</p>

<p align="center">
  <b>A GPU-rendered desktop music visualizer written in Rust.</b><br/>
  <i>WASAPI loopback capture, FFT signal processing, 17 visualizer styles, and an Apple-inspired UI.</i>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue?style=for-the-badge" alt="License" /></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-2021%20edition-orange?style=for-the-badge&logo=rust" alt="Rust 2021" /></a>
  <a href="#"><img src="https://img.shields.io/badge/platform-Windows%20x64-lightgrey?style=for-the-badge&logo=windows" alt="Platform" /></a>
</p>

---

## ⚡ Overview

**Rustilizer** captures what your PC is playing through WASAPI loopback, analyzes it, and draws it with `egui`/`eframe` over OpenGL. It stays still when nothing is playing, and repaints at 10 Hz until the sound returns.

The bars cover 30 Hz to 16 kHz with a 3 dB/octave boost, so the animation fills the whole window instead of gathering around the bass.

---

## 📸 Screenshots

Frames saved by the app's own renderer while replaying recorded music.

| | |
| :---: | :---: |
| ![Spectrum Bars with the bass in the center](assets/screenshots/spectrum_bars.png) | ![Matrix Rain in retro green](assets/screenshots/matrix_rain.png) |
| **Spectrum Bars** · Cyberpunk Neon | **Matrix Cyber Rain** · Matrix Retro |
| ![Circular Spectrum](assets/screenshots/circular.png) | ![Synthwave Outrun 3D](assets/screenshots/synthwave_grid.png) |
| **Circular Spectrum** · Aurora Borealis | **Synthwave Outrun 3D** · Synthwave 80s |
| ![Fire Storm](assets/screenshots/fire_storm.png) | ![Hollow Knight](assets/screenshots/hollow_knight.png) |
| **Fire Storm** · Fire & Ember | **Hollow Knight** · Hollow Knight Abyss |
| ![Spectral Loom](assets/screenshots/spectral_loom.png) | ![Chladni Cymatics](assets/screenshots/cymatics.png) |
| **Spectral Loom** · Kintsugi Obsidian | **Chladni Cymatics** · Botanical Noir |
| ![Voice Bars](assets/screenshots/voice_bars.png) | |
| **Voice Bars** · Cyberpunk Neon | |

---

## 🚀 Measured Performance

Measured on one PC (Windows 10, 8 logical cores) with `Get-Process` over about 11 seconds. These are not guarantees for other machines.

| Metric | Result |
| :--- | :--- |
| CPU with sound playing, 60 FPS limit | 12.5 - 12.9 % of one core |
| CPU while idle, with no audio arriving | 1.4 - 1.8 % of one core |
| Memory | 70 - 135 MB, varying between runs |
| Release executable | 5.5 MB |
| Memory allocations per frame on the audio path | 0, checked by `tests/alloc_tests.rs` |

The bars are relative to the loudest recent audio, because of the automatic gain. They are not calibrated levels.

---

## 🎨 17 Visualizer Styles

Each visualizer implements the `Visualizer` trait, so a new one needs no other changes:

1. **Spectrum Bars (LED Pro)** — Segmented LED columns with the bass in the center and treble toward both edges, gravity-falloff peak caps, and rising embers.
2. **Waveform (CRT Laser)** — Dual-pass laser oscilloscope beam with multi-layer neon aura, horizontal CRT scanline sweep, and reactive electron sparks.
3. **Circular Spectrum (Cyber Dial)** — Radial frequency analyzer with rotating calibration ticks, central reactor orb, and explosive bass shockwaves.
4. **Synthwave Outrun 3D** — 3D perspective scrolling neon wireframe grid, audio-reactive mountain skyline, and retro sun with horizontal slit cuts.
5. **Particle Cosmos** — Physics-based gravitational singularity with trailing embers and audio-driven repulsion shockwaves on bass kicks.
6. **Matrix Cyber Rain** — Retro green phosphor glyph streams with frequency-accelerated drop velocity and corner HUD reticles.
7. **Fire Storm** — Thermal flame columns, strongest bass in the center, with turbulent upward draft particles and floating ember sparks.
8. **Hollow Knight (Abyss Void)** — Swaying Void tendrils, rotating runic abyss circle, sloshing SOUL vessel, and floating dream essence spores.
9. **City of Tears (Rain & Spires)** — Gothic cathedral silhouette, audio-reactive falling rain, floor ripples, and central memorial fountain streams.
10. **Silksong (Thread & Needle)** — Hornet's needle pendulum swaying with bass energy, horizontal vibrating silk resonance strings, and golden spores.
11. **Oscilloscope (Lissajous)** — Classic X-Y harmonic phase trajectories with reticle crosshairs, drawn from two halves of the mono signal.
12. **Radial Bars (Sunburst)** — Segmented solar flare rays with pulsating outrun core.
13. **Frequency Rings (Shockwave)** — Concentric harmonic ripple waves expanding on beat transients.
14. **Audio Bezier Waves** — Multi-layered flowing harmonic ribbon waves with dynamic phase offsets.
15. **Spectral Loom** — Strings stretched from a central anchor to both edges; the bass plucks the middle ones and the treble the outer ones.
16. **Chladni Cymatics** — Sand on a vibrating plate gathers along the nodal lines; a beat can strike a new figure, more detailed the brighter the sound.
17. **Voice Bars** — Rounded bars centered on the window, like the ones in narration videos. They follow the voice band (100 Hz to 4 kHz) and the loudness of each syllable, and rest as a row of dots in silence.

---

## 🌈 15 Curated Color Palettes

- **Cyberpunk Neon** (`#FF007F` Neon Pink · `#00F0FF` Electric Cyan · `#FFE600` Bright Yellow)
- **Modern Indigo** (`#6366F1` Indigo · `#06B6D4` Cyan · `#A855F7` Purple)
- **Synthwave 80s** (`#FF1493` Hot Pink · `#FF4500` Sunset Orange · `#00FFFF` Cyan)
- **Aurora Borealis** (`#00FF87` Arctic Emerald · `#60EFFF` Sky Cyan · `#B478FF` Violet)
- **Spectre Ultraviolet** (`#7928CA` Ultraviolet · `#FF0080` Magenta · `#00DFD8` Bright Cyan)
- **Fire & Ember** (`#FF4500` Red Orange · `#FFD700` Gold · `#8B0000` Charcoal)
- **Ocean Depths** (`#00B4D8` Deep Cyan · `#90E0EF` Light Aqua · `#03045E` Navy)
- **Sunset Glow** (`#FF416C` Coral · `#FF4B2B` Amber · `#7209B7` Violet)
- **Aesthetic Pastel** (`#D8B4E2` Lavender · `#FFB6C1` Rose · `#A8E6CF` Mint)
- **Hollow Knight Abyss** (`#0A0C16` Obsidian · `#4CC9F0` Soul Blue · `#E0F2FE` Pale White)
- **Silksong Scarlet** (`#E63946` Silk Scarlet · `#F4A261` Hornet Amber · `#460F14` Burgundy)
- **City of Tears Dusk** (`#2A9D8F` Rain Teal · `#E0FBFC` Droplet Shimmer · `#1B2A38` Slate)
- **Matrix Retro** (`#33FF33` Phosphor Green · `#C8FFC8` Lead Glow · `#00B32C` Mid Green)
- **Kintsugi Obsidian** (`#F5B838` Burnished Gold · `#E07822` Molten Amber · `#0A090C` Obsidian)
- **Botanical Noir** (`#7FE0A2` Leaf Green · `#43BDB0` Fern Teal · `#F0D982` Pollen)

---

## 💎 Design System & User Interface

Inspired by **Apple Human Interface Guidelines** and modern design engineering:
- **Clean Immersion by Default**: Launches directly in a distraction-free visualizer canvas with all floating HUD menus hidden until summoned.
- **Frosted Acrylic Glassmorphism**: Translucent floating panels with subtle 1px specular border highlights and balanced padding.
- **macOS Traffic Light Window Controls**: Smooth interactive close, minimize, and maximize buttons with hover states.
- **Floating Quick Controls HUD**: Summon or dismiss instantly with `Ctrl + H` to tweak styles, palettes, gain sensitivity, and smoothing buffers.
- **Preferences Modal**: Access via `Ctrl+,` to switch between audio output loopback devices, microphones, FFT resolutions (512 – 4096), and target framerates.
- **Background Transparency**: Set it from 0 to 100 % in Preferences to float the visualizer over your desktop.
- **Instant Exit**: Exit the application at any time with `Ctrl + X` or the traffic light close button.
- **Persistent Preferences**: State is automatically persisted to `%APPDATA%\Rustilizer\Rustilizer\config\config.json`.

---

## ⌨️ Controls & Keyboard Shortcuts

| Shortcut | Description |
| :--- | :--- |
| `Ctrl + X` | **Exit / Close Application Immediately** |
| `Ctrl + H` | **Toggle Floating Quick Controls HUD (Open / Dismiss)** |
| `F11` | Toggle Immersive Fullscreen |
| `Ctrl + V` | Cycle to Next Visualizer Style, whatever the clipboard holds |
| `Ctrl + T` | Cycle to Next Color Theme |
| `Ctrl + ,` | Open Audio & DSP Preferences Modal |
| `ESC` | Dismiss Open Menus / Exit Fullscreen |
| **Drag the title bar** | Move the window |
| **Double-click the title bar** | Maximize / restore |
| **Drag a window edge** | Resize the window |

---

## 🏛️ System Architecture

Rustilizer is organized in layers, with the Strategy pattern for visualizers:

```mermaid
graph TD
    subgraph Audio_Layer [Audio Capture & DSP]
        WASAPI[CPAL WASAPI Loopback Engine] -->|Wait-Free SPSC Queue| FFT[FFT & Hann Windowing]
        FFT --> CAVA[CAVA Filter & Dynamic AGC]
        CAVA --> Metrics[AudioMetrics Extractor]
    end

    subgraph State_Layer [Application State]
        State[RustilizerApp Controller]
        Config[AppConfig - Serde Persistence]
        Themes[ThemeManager - 15 Palettes]
    end

    subgraph Plugin_Layer [Strategy Pattern Visualizers]
        Factory[VisualizerFactory]
        Trait[Visualizer Trait]
        Factory --> Trait
        Trait -.-> VStyles[17 Handcrafted Visualizers]
    end

    subgraph UI_Layer [Presentation Layer]
        Window[Frameless Window]
        HUD[Quick Controls HUD]
        Settings[Preferences Modal]
    end

    Audio_Layer -->|AudioMetrics| State_Layer
    State_Layer --> Plugin_Layer
    Plugin_Layer --> UI_Layer
```

---

## 🛠️ Building from Source

### Prerequisites
- [Rust toolchain](https://rustup.rs/) (last built with rustc 1.88.0)
- Windows 10/11 x64

### 1. Run in Development Mode
```bash
cargo run
```

### 2. Run the Tests
```bash
cargo test
```

### 3. Build the Release Executable
```bash
cargo build --release
```
The standalone executable, with its icon embedded, is placed at:
```
target/release/rustilizer.exe
```

---

## 📄 License

Distributed under the **MIT License**. See [LICENSE](LICENSE) for more information.

---

<p align="center">
  Crafted with ❤️ and 🦀 in <b>Rust</b>.
</p>
