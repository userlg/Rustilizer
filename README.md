<div align="center">

<img src="assets/icon.png" width="128" height="128" alt="Rustilizer icon">

# Rustilizer

**A music visualizer for Windows, written in Rust.**<br>
It listens to whatever your PC is playing and turns it into 17 live animations.

<a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-89b4fa?style=flat-square" alt="MIT license"></a>
<a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-2021-f9a875?style=flat-square&logo=rust&logoColor=white" alt="Rust 2021"></a>
<a href="https://github.com/emilk/egui"><img src="https://img.shields.io/badge/egui-0.29-cba6f7?style=flat-square" alt="egui 0.29"></a>
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-a6e3a1?style=flat-square&logo=windows&logoColor=white" alt="Windows 10 and 11">
<a href="https://github.com/userlg/Rustilizer/actions/workflows/ci.yml"><img src="https://github.com/userlg/Rustilizer/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>

<br><br>

<img src="assets/readme/hero.jpg" alt="Six Rustilizer styles: Voice Bars, Spectrum Bars, Chladni Cymatics, Synthwave Outrun, Spectral Loom and Circular Spectrum" width="100%">

<br><br>

<img src="assets/readme/demo.gif" alt="Rustilizer reacting to music: Spectrum Bars, Synthwave Outrun, Fire Storm, Spectral Loom and Circular Spectrum" width="720">

</div>

## Download

1. Get `Rustilizer-…-windows-x64.zip` from the [latest release](https://github.com/userlg/Rustilizer/releases/latest) and extract it.
2. Run `Rustilizer.exe`. There is nothing to install.
3. Play some music.

**Windows will probably warn you.** The app is not code-signed, so SmartScreen may show "Windows protected your PC". If you trust the file, choose **More info**, then **Run anyway**. On Windows 11, Smart App Control can block unsigned apps with no such option; in that case, build it from source.

To check that a download was built from this repository, compare its SHA-256 with the `.sha256` file in the release, or use the [GitHub CLI](https://cli.github.com/):

```bash
gh attestation verify <downloaded-zip> --repo userlg/Rustilizer
```

Tested on Windows 10 only. Reports from Windows 11 are welcome in [Issues](https://github.com/userlg/Rustilizer/issues).

## Why Rustilizer

- **Nothing to set up.** It captures your system audio through WASAPI loopback, so Spotify, YouTube, a game or a DAW all work without a virtual cable.
- **It moves with the music and stops with it.** Pause the song and the scene comes to rest; while nothing plays, it uses about 1.5 % of one CPU core.
- **Balanced from edge to edge.** The bars cover 30 Hz to 16 kHz with a 3 dB/octave tilt and the bass in the center, so the whole window moves, not just the left side.
- **Made to sit on your desktop.** Frameless window, background transparency from 0 to 100 %, and a 5.7 MB executable.
- **Keyboard first.** Change style with `Ctrl + V`, palette with `Ctrl + T`, and hide every menu until you need it.

## Build from source

You need the [Rust toolchain](https://rustup.rs/) and Windows 10 or 11.

```bash
git clone https://github.com/userlg/Rustilizer.git
cd Rustilizer
cargo run --release
```

Other commands:

```bash
cargo test            # 70 tests, no audio device or window needed
cargo build --release # target/release/rustilizer.exe, icon included
```

## Gallery

All 17 styles. Each frame was saved by the app's own visualizers and renderer while they processed real audio: a narration recording for Voice Bars and a music mix for the other 16.

<table>
  <tr>
    <td align="center" width="33%"><img src="assets/screenshots/voice_bars.png" alt="Voice Bars"><br><b>Voice Bars</b><br><sub>Cyberpunk Neon</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/spectrum_bars.png" alt="Spectrum Bars"><br><b>Spectrum Bars</b><br><sub>Cyberpunk Neon</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/cymatics.png" alt="Chladni Cymatics"><br><b>Chladni Cymatics</b><br><sub>Botanical Noir</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="assets/screenshots/spectral_loom.png" alt="Spectral Loom"><br><b>Spectral Loom</b><br><sub>Kintsugi Obsidian</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/synthwave_grid.png" alt="Synthwave Outrun 3D"><br><b>Synthwave Outrun 3D</b><br><sub>Synthwave 80s</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/circular.png" alt="Circular Spectrum"><br><b>Circular Spectrum</b><br><sub>Aurora Borealis</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="assets/screenshots/waveform.png" alt="Waveform"><br><b>Waveform</b><br><sub>Ocean Depths</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/fire_storm.png" alt="Fire Storm"><br><b>Fire Storm</b><br><sub>Fire &amp; Ember</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/matrix_rain.png" alt="Matrix Cyber Rain"><br><b>Matrix Cyber Rain</b><br><sub>Matrix Retro</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="assets/screenshots/radial_bars.png" alt="Radial Bars"><br><b>Radial Bars</b><br><sub>Sunset Glow</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/oscilloscope.png" alt="Oscilloscope"><br><b>Oscilloscope</b><br><sub>Modern Indigo</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/audio_waves.png" alt="Audio Bezier Waves"><br><b>Audio Bezier Waves</b><br><sub>Aurora Borealis</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="assets/screenshots/hollow_knight.png" alt="Hollow Knight"><br><b>Hollow Knight</b><br><sub>Hollow Knight Abyss</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/city_of_tears.png" alt="City of Tears"><br><b>City of Tears</b><br><sub>City of Tears Dusk</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/silksong.png" alt="Silksong"><br><b>Silksong</b><br><sub>Silksong Scarlet</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><img src="assets/screenshots/particles.png" alt="Particle Cosmos"><br><b>Particle Cosmos</b><br><sub>Spectre Ultraviolet</sub></td>
    <td align="center" width="33%"><img src="assets/screenshots/frequency_rings.png" alt="Frequency Rings"><br><b>Frequency Rings</b><br><sub>Synthwave 80s</sub></td>
  </tr>
</table>

## 17 styles

| Style | What you see |
| :--- | :--- |
| **Voice Bars** | Rounded bars centered on the window, like the ones in narration videos. They rest as a row of dots in silence. |
| **Spectrum Bars** | LED columns with the bass in the center, falling peak caps and rising embers. |
| **Waveform** | A laser oscilloscope trace with a CRT scanline sweep. |
| **Circular Spectrum** | A radial analyzer around a glowing core that pulses with the bass. |
| **Synthwave Outrun 3D** | A neon grid scrolling toward a striped sun, with mountains that follow the music. |
| **Particle Cosmos** | Particles pulled by gravity and pushed out by each kick drum. |
| **Matrix Cyber Rain** | Green phosphor glyphs; each column falls faster when its frequency band is loud. |
| **Fire Storm** | Flame columns, strongest in the center, with drifting sparks. |
| **Hollow Knight** | Swaying void tendrils, a rotating rune circle and a sloshing soul vessel. |
| **City of Tears** | A gothic skyline in the rain, with ripples on the floor. |
| **Silksong** | A needle pendulum swinging with the bass over vibrating silk strings. |
| **Oscilloscope** | Lissajous figures drawn from the signal. |
| **Radial Bars** | Segmented rays around a pulsing core. |
| **Frequency Rings** | Rings that ripple out on each beat. |
| **Audio Bezier Waves** | Layered ribbons that flow with the harmonics. |
| **Spectral Loom** | Strings stretched from a center anchor to both edges, plucked by the spectrum. |
| **Chladni Cymatics** | Sand on a vibrating plate that gathers along the nodal lines; a beat can strike a new figure. |

Each style implements one `Visualizer` trait, so a new one is a single file plus two lines in `src/visualizers/mod.rs`.

## 15 palettes

Every style can use any palette. Switch with `Ctrl + T`.

<img src="assets/readme/palettes.png" alt="The 15 color palettes as gradients: Cyberpunk Neon, Modern Indigo, Synthwave 80s, Aurora Borealis, Spectre Ultraviolet, Fire and Ember, Ocean Depths, Sunset Glow, Aesthetic Pastel, Hollow Knight Abyss, Silksong Scarlet, City of Tears Dusk, Matrix Retro, Kintsugi Obsidian and Botanical Noir" width="100%">

## Controls

| Key | Action |
| :--- | :--- |
| `Ctrl + V` | Next style |
| `Ctrl + T` | Next palette |
| `Ctrl + H` | Show or hide the quick controls |
| `Ctrl + ,` | Preferences: audio device, FFT size, frame rate, transparency |
| `F11` | Fullscreen |
| `Esc` | Close menus or leave fullscreen |
| `Ctrl + X` | Quit |

Drag the title bar to move the window, double-click it to maximize, and drag any edge to resize. Your settings are saved to `%APPDATA%\Rustilizer\Rustilizer\config\config.json`.

## Performance

Measured on one PC (Windows 10, 8 logical cores) with `Get-Process` over about 11 seconds. Other machines will differ.

| | Result |
| :--- | :--- |
| CPU with music playing, 60 FPS | 12.5 – 12.9 % of one core |
| CPU when nothing is playing | 1.4 – 1.8 % of one core |
| Memory | 70 – 135 MB |
| Executable | 5.7 MB |
| Allocations per frame on the audio path | 0, checked by `tests/alloc_tests.rs` |

The bar heights are relative to the loudest recent audio, because of the automatic gain. They are not calibrated levels.

## How it works

```mermaid
graph LR
    A[WASAPI loopback] -->|wait-free queue| B[Hann window + FFT]
    B --> C[Smoothing + automatic gain]
    C --> D[AudioMetrics]
    D --> E[Visualizer trait]
    E --> F[egui / OpenGL]
```

The audio thread pushes samples into a wait-free queue. Each frame, the app runs an FFT, groups it into 64 logarithmic bars, smooths them, and hands the result to the active style. Animation is based on elapsed time, so it looks the same at 30 or 144 FPS.

## License

[MIT](LICENSE). Release downloads include the licenses of the libraries and fonts they contain, in `THIRD_PARTY_LICENSES.txt`.
