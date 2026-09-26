# 🦀 Rustilizer — Ultra-Performance Modern Desktop Audio Visualizer

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Rust](https://img.shields.io/badge/rust-2021%20edition-orange)
![License](https://img.shields.io/badge/license-MIT-green)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-lightgrey)

**Rustilizer** is a next-generation desktop audio visualizer engineered in **Rust**. Built as the architectural and performance successor to EchoPy, Rustilizer delivers instant double-click startup (<50ms), native Windows WASAPI loopback audio capture, zero GC latency, and GPU-accelerated rendering at 60 - 144+ FPS with minimal resource usage (<30MB RAM vs 300MB+ in Python).

---

## ✨ Features & Enhancements

### 🚀 Rust vs Python (EchoPy) Evolution
| Metric / Feature | EchoPy (Python + PySide6) | Rustilizer (Pure Rust + eframe) |
| :--- | :--- | :--- |
| **Startup Time** | ~3.5 - 6.0 seconds (Unpacking PyInstaller DLLs) | **< 0.05 seconds (Instant native launch)** |
| **Executable Size**| ~120 - 160 MB | **~6.7 MB standalone single binary** |
| **RAM Usage** | 180 - 350 MB | **~24 - 35 MB** |
| **CPU / DSP Latency** | Python GIL + interpreter overhead (~15-25ms) | **Zero-allocation real-time SIMD FFT (<1ms)** |
| **Framerate / Jitter** | GC spikes during particle bursts (45-60 FPS) | **Locked 60 - 144+ FPS smooth GPU pipeline** |
| **Icon Embedding** | Requires runtime extraction | **Native PE resource compiled inside `.exe`** |

---

### 🎨 14+ Real-Time Visualizer Styles
1. **Spectrum Bars (LED Pro)** - Segmented LED frequency columns with gravity peak drop markers and rising embers.
2. **Waveform (CRT Laser)** - High-definition laser oscilloscope beam with multi-layer neon aura and reactive electron sparks.
3. **Circular Spectrum (Cyber Dial)** - Radial frequency analyzer with rotating cybernetics dial and explosive bass shockwaves.
4. **Synthwave Outrun 3D** - 3D perspective scrolling neon wireframe grid, audio-reactive mountains, and pulsating retro sun with horizontal slit cuts.
5. **Particle Cosmos** - Physics particle field with gravitational singulatory, trailing embers, and explosive bass repulsion bursts.
6. **Matrix Cyber Rain** - Cyberpunk digital matrix glyph streams with audio-accelerated drop velocity and glowing HUD.
7. **Fire Storm** - Dynamic thermal flame pillars with turbulent convection and rising embers.
8. **Hollow Knight (Abyss Void)** - Void tendrils swaying with audio, rotating abyss rune dial, sloshing SOUL vessel, and dream essence spores.
9. **City of Tears (Rain & Spires)** - Gothic cathedral spires, audio-reactive falling rain, water floor ripples, and memorial fountain streams.
10. **Silksong (Thread & Needle)** - Hornet needle pendulum responding to bass, horizontal vibrating resonance silk strings, and golden spores.
11. **Oscilloscope (Lissajous)** - Classic X-Y Lissajous phase trajectories with CRT phosphor persistence decay and reticle grid.
12. **Radial Bars (Sunburst)** - Segmented solar flare rays with pulsing outrun core.
13. **Frequency Rings (Shockwave)** - Expanding concentric harmonic ripple rings and diamond sparkles on beat hits.
14. **Audio Bezier Waves** - Multi-layered flowing harmonic neon ribbon waves with dynamic phase offsets.

---

### 🌈 12 Premium Color Themes
- **Cyberpunk Neon** (Neon Pink, Electric Cyan, Bright Yellow)
- **Modern Indigo** (Indigo, Cyan, Purple)
- **Synthwave 80s** (Hot Pink, Dark Orange, Outrun Cyan)
- **Aurora Borealis** (Arctic Emerald, Sky Cyan, Violet)
- **Spectre Ultraviolet** (Ultraviolet, Cyan Neon, Magenta)
- **Fire & Ember** (Flame Red, Radiant Gold, Ash Charcoal)
- **Ocean Depths** (Navy, Aquamarine, Glacier Cyan)
- **Sunset Glow** (Deep Violet, Coral Red, Amber)
- **Aesthetic Pastel** (Lavender, Rose, Mint)
- **Hollow Knight Abyss** (Ancient Basin Obsidian, Soul Blue, Mask White)
- **Silksong Scarlet** (Ash Burgundy, Silk Scarlet, Hornet Gold)
- **City of Tears Dusk** (Gothic Slate, Rain Teal, Droplet Shimmer)

---

## ⌨️ Keyboard Shortcuts & Controls

- `F11` — Toggle Fullscreen
- `Ctrl+H` — Show / Hide Floating Quick Controls HUD
- `Ctrl+V` — Cycle Next Visualizer Style
- `Ctrl+T` — Cycle Next Color Theme
- `Ctrl+,` — Open Audio & Preferences Settings Dialog
- `ESC` — Close Settings Dialog / Exit Fullscreen
- **Drag Anywhere on Titlebar** — Smooth frameless window dragging

---

## 🏛️ Architecture & Clean Code

Rustilizer follows a decoupled, Layered Clean Architecture adhering to SOLID principles:

```
Rustilizer/
├── assets/                   # Embedded application icon (.ico & .png)
├── build.rs                  # Winres resource compiler embedding icon and manifest
├── src/
│   ├── main.rs               # Window lifecycle and initialization
│   ├── app.rs                # Main application state & rendering loop
│   ├── config.rs             # Persistent settings (%LOCALAPPDATA%/Rustilizer/config.json)
│   ├── utils.rs              # Math, Bezier, and color utilities
│   ├── audio/                # Audio capture & DSP pipeline
│   │   ├── capture.rs        # CPAL WASAPI Loopback stream capture & device enumeration
│   │   ├── dsp.rs            # FFT transformation, Hann windowing, log binning, beat detection
│   │   ├── filter.rs         # CAVA exponential decay filter with dynamic AGC
│   │   └── metrics.rs        # Normalized audio metric data structs
│   ├── theme/                # Theme engine & color palettes
│   │   ├── palette.rs        # ColorTheme struct with gradient interpolation
│   │   └── mod.rs            # ThemeManager
│   ├── visualizers/          # Strategy Pattern Plugin System
│   │   ├── mod.rs            # Visualizer trait and factory registry
│   │   └── *.rs              # 14 distinct visualizer implementations
│   └── ui/                   # Modular UI overlays
│       ├── titlebar.rs       # Custom glassmorphic titlebar with window controls
│       ├── quick_menu.rs     # Floating quick controls HUD
│       └── settings_dialog.rs# Full audio/visual configuration modal
└── tests/                    # Comprehensive unit and integration test suites
```

---

## 🛠️ Building & Running

### Run in Development Mode:
```bash
cargo run
```

### Run Automated Tests:
```bash
cargo test
```

### Build Production Release Binary:
```bash
cargo build --release
```
The compiled standalone executable is generated at `target/release/rustilizer.exe` (or `Rustilizer.exe`). Simply **double-click** to run!
