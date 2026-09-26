# Rustilizer — Project Context

## Overview
**Rustilizer** is a high-performance, real-time desktop music visualizer written in pure **Rust**. It represents the modern architectural evolution of EchoPy, delivering instant launch, zero GC latency, GPU-accelerated rendering, and native WASAPI audio loopback.

## Tech Stack
- **Language**: Rust 2021 Edition (rustc 1.88+)
- **GUI & Graphics**: `eframe` / `egui` (Hardware-accelerated immediate mode rendering via Glow/WGPU)
- **Audio Capture**: `cpal` (Native Windows WASAPI Loopback with multichannel downmixing)
- **Signal Processing (DSP)**: `rustfft` (SIMD FFT), Hann windowing, CAVA exponential decay filter, AGC
- **Configuration & Persistence**: `serde`, `serde_json`, `directories` (%LOCALAPPDATA%/Rustilizer/config.json)
- **Windows Integration**: `winres` (Embedded multi-resolution .ico and high-DPI manifest)

## Architecture & Design System
- **Layered Clean Architecture**:
  - `audio`: Audio capture, lock-free ring buffer, FFT transform, CAVA smoothing, multi-band metrics.
  - `theme`: Palette management with dynamic gradient interpolation and ambient glow colors.
  - `visualizers`: Extensible plugin system (Strategy Pattern via `Visualizer` trait).
  - `ui`: Glassmorphic titlebar with Apple macOS traffic lights, floating frosted glass quick HUD, segmented settings modal with sidebar, Emil Kowalski design engineering micro-interactions.
  - `config`: Persistent user preferences (%LOCALAPPDATA%/Rustilizer/config.json).

## Design System & Polish
- **Apple Human Interface Guidelines (HIG)**: Translucent glassmorphism, subtle 1px specular lighting borders, refined typography hierarchy, and traffic light window controls.
- **Emil Kowalski Design Principles**: Direct manipulation, fluid micro-interactions, subtle feedback hover states, high affordance pills, zero visual clutter.
- **Nano Banana Pro App Icon**: Embedded squircle icon blending a metallic Rust crab with glowing neon audio spectrum rings, synthesized and converted to native Windows `.ico` and multi-scale `.png`.

## Current State (v1.0.0)
- **Styles**: 14 distinct visualizers (Spectrum Bars LED, Waveform CRT, Circular Tech Dial, Synthwave 3D Outrun, Particle Cosmos, Matrix Cyber Rain, Fire Storm, Hollow Knight Void, City of Tears, Silksong Thread, Oscilloscope Lissajous, Radial Bars, Frequency Rings, Audio Bezier Waves).
- **Themes**: 12 custom color palettes (Modern Cyan, Cyberpunk Neon, Aurora, Spectre, Synthwave, Fire & Ember, Ocean, Sunset, Pastel, Hollow Knight, Silksong, City of Tears).
## Active Skills Ecosystem
- `find-skills`: Discovery and installation of agent skills from Vercel Labs & skills.sh.
- `rust-performance-expert`: Zero-cost abstractions, lock-free ring buffers, SIMD DSP, and memory layout optimization.
- `design-engineering-apple-hig`: Micro-interactions, Emil Kowalski design engineering, frosted acrylic glass, and Apple HIG.
- `audio-dsp-visualizer-pro`: FFT windowing, logarithmic frequency binning, CAVA ballistics, ISO 226 equal-loudness, and dynamic AGC.
- `creative-canvas-visualizations`: Procedural math, 3D perspective grids, Lissajous curves, and particle physics.
- `optimizador-prompts-maestro`: C-O-R-E framework for prompt hygiene and precision engineering.
- `detective-debugging`: Heuristic diagnostic trees for audio streams, frame rate budgets, and Rust borrow checker patterns.


