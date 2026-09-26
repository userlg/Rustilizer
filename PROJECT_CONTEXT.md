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

## Architecture
- **Layered Clean Architecture**:
  - `audio`: Audio capture, lock-free ring buffer, FFT transform, CAVA smoothing, multi-band metrics.
  - `theme`: Palette management with dynamic gradient interpolation and ambient glow colors.
  - `visualizers`: Extensible plugin system (Strategy Pattern via `Visualizer` trait).
  - `ui`: Glassmorphic titlebar, floating quick HUD, settings modal, viewport controls.
  - `config`: Persistent user preferences.

## Current State (v1.0.0)
- **Styles**: 14 distinct visualizers (Spectrum Bars LED, Waveform CRT, Circular Tech Dial, Synthwave 3D Outrun, Particle Cosmos, Matrix Cyber Rain, Fire Storm, Hollow Knight Void, City of Tears, Silksong Thread, Oscilloscope Lissajous, Radial Bars, Frequency Rings, Audio Bezier Waves).
- **Themes**: 12 custom color palettes (Modern Cyan, Cyberpunk Neon, Aurora, Spectre, Synthwave, Fire & Ember, Ocean, Sunset, Pastel, Hollow Knight, Silksong, City of Tears).
- **Audio Loopback**: Windows WASAPI default loopback & device selector.
