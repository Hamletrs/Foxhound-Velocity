# Foxhound Velocity Roadmap

**Performance. Precision. Stability.**

This roadmap outlines the engineering milestones for **Foxhound Velocity** starting from `v0.1.0 — Experimental Preview` (`rtx4060-gemini-round2` and subsequent waves). None of the future targets below are guaranteed or already achieved; each milestone requires strict A/B verification, zero regressions, and stability validation.

---

## Performance Targets (Native Rendering, Frame Generation OFF)

| Milestone | Target Native FPS | Frame Time Budget | Primary Bottlenecks Addressed |
|---|---:|---:|---|
| **Intermediate Target** | **20 FPS** | `<= 50.00 ms` | CPU `submitting` coherence overhead (`refreshes`, `GetWriteWatch`, `card_steps` planning) |
| **Advanced Target** | **25 FPS** | `<= 40.00 ms` | Remaining `ExecuteIndirect` mesh draw fragmentation + GPU compute dispatch hotspots |
| **Final Target** | **30 FPS** | `<= 33.33 ms` (`p95 <= 33.33 ms`) | End-to-end CPU+GPU pipeline balance, `p95/p99` frame-pacing consistency |

---

## Engineering Workstreams

### 1. CPU Coherence & Submitting Throughput
- Replace full-region mirror refreshes (e.g., 174 MiB heap swept ~21×/frame) with producer-driven dirty-page indexing (`CPU -> GPU` without sweeping `GetWriteWatch` over hundreds of MB, and `GPU -> CPU` via UAV write bitmaps).
- Deduplicate equivalent refresh requests before batching while preserving barrier and fence ordering.
- Evaluate persistent shared / ReBAR (`CUSTOM_HEAP`) placement for read-mostly geometry buffers.

### 2. GPU Indirect Submission & Shader Specialization
- Workgroup-level Multi-Draw / cohort merging for remaining `ExecuteIndirect` mesh dispatches.
- Wave64-to-Wave32 semantic specialization in `victory-shader` for top compute dispatches to reduce LDS barriers and register pressure.

### 3. Visual Accuracy, Flicker Fixes & Texture Streaming
- Synchronized in-game validation of the descriptor-generation binding fix (`52e219e`) to eliminate slot-rewrite race conditions.
- Isolate `VICTORY_KEEP_SHOWN` (`Kin::Moved` / `Kin::Sized`) and barrier ordering (`VICTORY_ORDER_INDIRECT_TEXTURE_BARRIERS`) to resolve remaining texture flicker and tinting anomalies.
- Improve texture streaming responsiveness under 8 GB WDDM VRAM budgets without causing pop-in or OOMs.

### 4. Stutter Reduction, Audio & Input Latency
- Reduce `p95` / `p99` frame-time spikes during scene transitions and PSO compilation.
- Trace XMA / XAudio2 radio distortion with Windows Performance Recorder (`VICTORY_XMA_TIMING=1`) and expand DSP convolution coverage beyond mono 1024-frame streams.
- Measure end-to-end input-to-photon latency with NVIDIA Reflex Boost and optional Frame Generation.

### 5. Memory Stability & Broader GPU Compatibility
- Implement adaptive flight-slot throttling (`VICTORY_PRESSURE_FLIGHTS`) when Windows commit headroom tightens, replacing manual `-Recovery` switching.
- Maintain portable `x86-64-v3` binary compatibility while expanding tuned presets beyond 8 GB RTX 4060 Laptop GPUs (10–12 GB+ NVIDIA GPUs, AMD RDNA2/RDNA3, and desktop CPUs).
