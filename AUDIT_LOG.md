# Rustilizer — Universal Audit Log

All architectural decisions, major changes, errors, and resolutions are recorded here.

## 2026-09-26 - Project Inception & Migration from EchoPy
- **Decision**: Transition from Python (EchoPy / PySide6 / PyAudioWPatch) to Rust (`eframe` / `egui` / `cpal` / `rustfft`).
  - *Rationale*: Python introduces ~120MB packaging overhead, GC pauses during heavy particle simulations, and high startup latency. Rust provides sub-50ms instant boot, <30MB RAM usage, deterministic 60-144+ FPS rendering, and zero-allocation DSP.
- **Icon Generation**: Generated custom squircle app icon using Nano Banana Pro AI image synthesis with Apple HIG design principles (translucent glassmorphic layers, golden ratio curvature, specular neon reflections, and metallic crab crest). Converted into native multi-resolution Windows `.ico` and 1024x1024 `.png` under `assets/`.
- **Architecture**: Implemented Layered Clean Architecture and Strategy Pattern for visualizers via `Visualizer` trait.
- **Audio Capture**: Implemented CPAL WASAPI Loopback capture with ring buffer, Hann windowing, and CAVA exponential smoothing.
- **Design Overhaul (Apple HIG & Emil Kowalski Principles)**:
  - Upgraded Titlebar with authentic macOS-style traffic lights (Close, Minimize, Maximize) with hover states, live FPS pill badge, and subtle 1px specular border highlights.
  - Implemented frosted acrylic glass HUD (`QuickMenu`) with segmented pill style selector, color swatch indicators, and responsive micro-interactions.
  - Re-architected `SettingsDialog` with sidebar navigation (Display, Audio & DSP, Colors & Theme, Behavior, About), subtle toggle switches, spring-like layout hierarchy, and non-intrusive sliders.
- **Licensing & Documentation**:
  - Authored MIT License.
  - Authored comprehensive English `README.md` with Shields.io badges, architecture diagrams, performance benchmarks, and key shortcuts.
- **Skills Ecosystem & Tooling**:
  - Installed `find-skills` (Vercel Labs official open agent skill).
  - Installed curated specialized skill stack: `rust-performance-expert`, `design-engineering-apple-hig`, `audio-dsp-visualizer-pro`, `creative-canvas-visualizations`, `optimizador-prompts-maestro`, and `detective-debugging`.
- **Keyboard Shortcuts & Window UX Enhancements**:
  - Implemented `Ctrl + X` shortcut to instantly close/exit the application gracefully.
  - Configured HUD quick controls to be hidden (`show_controls: false`) by default on launch for a clean, immersive visualizer experience.
  - Integrated bidirectional toggle on `Ctrl + H` to summon and dismiss the Quick Controls HUD cleanly.
  - Enhanced ESC key to dismiss open HUDs and modals before exiting fullscreen.

## 2026-11-01 - Simpler Window & New Icon
- **Titlebar**: Removed the Controls and Preferences buttons. Both remain available through `Ctrl + H` and `Ctrl + ,`.
- **Transparent Background**: Added a Preferences option, later replaced by a 0-100 % slider (`background_transparency`). It replaces `background_opacity` and `background_image_path`, which nothing read.
- **Icon**: Replaced the metallic crab with a flat design inspired by a musical measure. The concept and palette came from ChatGPT; the image was generated through Codex's Runway connector by the `gemini-3-pro-image` model.

## 2026-11-01 - Senior Review Applied
- **Review**: ChatGPT reviewed the project in the role of a senior developer. Each finding was checked against the code, a measurement or the library's documentation before acting on it. Accepted and rejected findings are in `IMPROVEMENT_PLAN.md`.
- **Audio Queue**: Replaced the mutex in the audio callback with `rtrb`, because cpal runs the callback on a dedicated high-priority thread and a lock there can wait on the UI.
- **Beat Detection**: Compares raw bass bars with their recent average, because the smoothed bars fall too slowly to show the gap between two kicks. Caught by a kick-train test.
- **Repaint**: Honours `fps_limit` and drops to 10 Hz when idle. The FPS pill shows about 10 during silence, which is expected.
- **Setting Renamed**: `smoothing` became `bar_smoothing`, because the old values meant the opposite and must not be read with the new meaning.
- **Measurement Correction**: An earlier CPU figure labelled as silence was probably taken with audio playing. The idle figures now come from builds without capture.
- **Icon**: Replaced the bars and curve with a musical staff and a beamed note, as the owner asked. Codex has no image tool with this account, so ChatGPT proposed three SVG drawings, and its recommended one was refined by hand for legibility at small sizes. The source is `assets/icon.svg`.

## 2026-11-01 - Balanced Animation
- **Problem**: The owner's recording showed animation mostly on the left. Replaying its audio through the DSP confirmed it: the right third of the bars passed 0.15 only 2 % of the time, and Spectrum Bars and Fire Storm had centroids of -0.42 and -0.45.
- **Spectral Tilt**: Bars now range from 30 Hz to 16 kHz with a 3 dB/octave boost. ChatGPT proposed a 3x linear boost, but simulating it left the treble active only 11 % of the time. 4.5 dB/octave and above made the treble dominate.
- **Mirror**: Spectrum Bars and Fire Storm place the bass in the center. Per-bar normalization was rejected because it invents movement in bands with little content.
- **AGC Floor**: Raised to 0.002, because the boost would otherwise turn faint hiss into tall bars.
- **Result on the same recording**: Every visualizer's centroid is within 0.08 of the center. Hollow Knight, Synthwave and Matrix Rain needed no mirror.

## 2026-11-02 - Found While Taking Screenshots
- **Title Bar**: The window buttons and the FPS pill were placed at the top edge of the bar, so the red button was cut in half and the yellow and green ones were not visible. They are now centered on the bar.
- **Matrix Glyphs**: The katakana characters are not in egui's monospace font and were drawn as empty boxes. The set now holds only characters in the font, checked by a test.
- **Screenshots**: Saved from the app's renderer, replaying the owner's recording in a scratch build. No sound was played and the desktop was not captured.

## 2026-11-02 - Retro Green Matrix
- **Matrix Rain**: Always draws in green CRT phosphor, as the owner asked, so the color theme no longer changes its glyphs. The theme still sets the background.
- **Palette**: Added Matrix Retro, with the same greens, so the other visualizers can use them too.

## 2026-11-02 - Ctrl+V With Any Clipboard
- **Problem**: egui-winit 0.29.1 turns Ctrl+V into a paste and sends nothing if the clipboard has no text, so the shortcut only worked with text copied.
- **Fix**: `PasteShortcut` also accepts the key's release, which always arrives, and fires once per press. With no text in the clipboard, the style changes on release instead of on press.

## 2026-11-03 - Two New Visualizers and Two Palettes
- **Process**: ChatGPT (Codex) and Gemini (agy) each proposed three visualizers and three palettes. One idea from each was kept; the polygon tunnel was set aside because it looked too much like Frequency Rings, and the icy palettes too much like Ocean Depths.
- **Spectral Loom** (from ChatGPT): 32 strings, mirrored left and right, with the bass on the middle strings.
- **Chladni Cymatics** (from Gemini): 900 grains of sand shaken in proportion to the plate's vibration, so they gather on the nodal lines. The step grows with the square root of dt, so the sand spreads alike at any frame rate. A beat changes the figure at most every 2 s.
- **Palettes**: Kintsugi Obsidian (from Gemini) and Botanical Noir (from ChatGPT).
- **Balance**: With the owner's recording, the horizontal centroid is +0.01 for Spectral Loom and -0.00 for Chladni Cymatics.
- **Review**: Both assistants reviewed the code. Applied: a full reset of Cymatics and a clearer comment. Rejected after checking: that `Shape::line` does not exist in egui 0.29 (it compiles), and that a negative dt could cause NaN (the app clamps dt to 0..0.1).

## 2026-11-08 - Voice Bars
- **Process**: ChatGPT (Codex) and Gemini (agy) proposed the design as motion graphics consultants. Kept from both: rounded pills, 30 ms attack and 170 ms release, square root compression, a bell that makes the center taller, color by distance from the center, no reflection. 41 bars with one in the center, each filling 65% of its step, the set taking at most 60% of the window width.
- **Correction**: ChatGPT placed the voice band at bars 2..40. With 64 log bars from 30 Hz to 16 kHz, 100 Hz to 4 kHz are bars 12..49.
- **Tuned by measuring**: Replaying the owner's recording through the real DSP showed the first version barely moving (0.08 units per second) and drawing the same diamond in every frame, because the normalized spectrum changes slowly. Two changes fixed it: the bars also follow the loudness of the waveform against a fading memory of its maximum (motion 0.69 per second), and 70% of the mean is taken away from the spectrum so the peaks of each sound show (texture between neighbors doubled). Normalizing each bar on its own was rejected: 40% of the frame-to-frame changes reversed direction, so the bars trembled.
- **Review**: Both assistants reviewed the code. Applied: the loudness memory pauses in silence, so the first syllable after a long pause is not a burst; a NaN sample can no longer spread to the bars; halos no longer overlap; bars never get wider than their step. Each has a test.
- **Balance**: Horizontal centroid +0.00 with the owner's recording.
