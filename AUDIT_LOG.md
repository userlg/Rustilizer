# Rustilizer — Universal Audit Log

All architectural decisions, major changes, errors, and resolutions are recorded here.

## 2026-09-26 - Project Inception & Migration from EchoPy
- **Decision**: Transition from Python (EchoPy / PySide6 / PyAudioWPatch) to Rust (`eframe` / `egui` / `cpal` / `rustfft`).
  - *Rationale*: Python introduces ~120MB packaging overhead, GC pauses during heavy particle simulations, and high startup latency. Rust provides sub-50ms instant boot, <30MB RAM usage, deterministic 60-144+ FPS rendering, and zero-allocation DSP.
- **Icon Generation**: Generated a custom high-tech cybernetic logo blending a metallic crab with glowing neon audio spectrum waves. Converted to native Windows `.ico` and high-res `.png` under `assets/`.
- **Architecture**: Implemented Layered Clean Architecture and Strategy Pattern for visualizers via `Visualizer` trait.
- **Audio Capture**: Implemented CPAL WASAPI Loopback capture with ring buffer, Hann windowing, and CAVA exponential smoothing.
