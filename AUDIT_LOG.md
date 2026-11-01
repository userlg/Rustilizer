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
- **Transparent Background**: Added a Preferences option. It replaces `background_opacity` and `background_image_path`, which nothing read.
- **Icon**: Replaced the metallic crab with a flat design inspired by a musical measure. The concept and palette came from ChatGPT; the image was generated through Codex's Runway connector by the `gemini-3-pro-image` model.



