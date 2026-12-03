# Foxhound-RTX4060-Optimized

An optimization-focused fork of [foxhound](https://github.com/readmet3xt-lab/foxhound) (`v0.8.2` base, originally forked from [VIctory](https://github.com/Marvisak/VIctory)) — a native Windows compatibility layer that runs a user-supplied Xbox Series title on PC using Direct3D 12, DXIL shader translation, and HLE runtime services.

### At a Glance

| Aspect | Summary |
|---|---|
| **Status** | **Experimental** — active development toward a native 30 FPS (`<= 33.33 ms`) baseline on 8 GB VRAM laptops; not yet at stable 30 FPS in heavy scenes. |
| **Target Hardware** | **8 GB VRAM / 32 GB RAM laptops** — profiled on **NVIDIA GeForce RTX 4060 Laptop GPU** (Ada Lovelace, 8 GB GDDR6) + **Intel Core i7-13620H** (Raptor Lake, 16 threads, AVX2/VAES/FMA) on Windows 11 x64. |
| **Performance** | **+102% native FPS** vs stock `v0.8.2` in Series X 1440p (`6.53 -> 13.19 FPS` avg in Round 3 PGO); **+12.34% (`13.34 -> 14.99 FPS`)** in Series S DLSS Performance strict A/B (`rtx4060-arch-exp` vs Round 5); **~23.14 presented FPS** with opt-in DLSS Frame Generation (`12.02` native). |
| **Default Branch** | `codex/rtx4060-stability` (all 5 public branches compile cleanly without proprietary files; external `VICTORY_BCPACK_TABLES` required at runtime for BCPack textures). |

> **Modified Derivative Work Notice (GNU GPLv3 §5):**  
> This repository is a modified version of `readmet3xt-lab/foxhound` (`v0.8.2`, upstream `7281175` / public `36d9858`), updated through December 2026 with architectural, graphics, audio, and stability optimizations. In accordance with the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**, all modified source code in this repository is licensed under `GPL-3.0-or-later` (see [LICENSE](LICENSE)).

> **Asset Policy & Legal Notice — No Game Files Included:**  
> **This repository contains no proprietary game files, executables, shaders, textures, audio, keys, decryption tools, BCPack constant tables, or screenshots.** You must supply your own legally obtained copy of the title (`game_scarlett_master.exe` Xbox Series build `v1.0.2.1`) and external runtime files outside the repository. This project is not affiliated with or endorsed by the title's developer or publisher, Microsoft/Xbox, NVIDIA, or AMD. See [docs/asset-policy.md](docs/asset-policy.md).

---

## Table of Contents

1. [Project Description](#project-description)
2. [Architectural Optimizations](#architectural-optimizations)
3. [Graphics, Audio & Stability Improvements](#graphics-audio--stability-improvements)
4. [Real-World Performance Benchmarks](#real-world-performance-benchmarks)
5. [Tested Hardware & Environment](#tested-hardware--environment)
6. [Build & Usage Instructions](#build--usage-instructions)
7. [Known Issues](#known-issues)
8. [Future Goals (`rtx4060-gemini-round2`)](#future-goals-rtx4060-gemini-round2)
9. [Original Developer Credits & Acknowledgments](#original-developer-credits--acknowledgments)
10. [License & Copyright](#license--copyright)

---

## Project Description

Running an Xbox Series title natively through a translation layer on an **8 GB VRAM / 32 GB DDR4 laptop** exposes severe bottlenecks that do not appear on 12 GB+ desktop GPUs:

- **WDDM 8 GB VRAM saturation (~6.85–7.18 GiB usable budget)** forcing geometry/window buffers onto shared system RAM over PCIe Gen4 x8.
- **CPU `submitting` thread stalls** caused by mirror-copy memory coherence (`GetWriteWatch` syscalls, full-heap shadow refreshes, `card_steps` planning, and synchronous `ask_more` fallbacks).
- **Thousands of fragmented `ExecuteIndirect` draws per frame** (~3,700–4,500 commands/frame) under-occupying 24 Ada Lovelace SMs due to per-draw descriptor table/CBV changes.
- **32 GiB host commit pressure** leading to `E_OUTOFMEMORY` (`0x8007000E`), device hangs, and shader/pipeline warmup contention across launches.

`Foxhound-RTX4060-Optimized` preserves upstream Foxhound's runtime architecture and asset policy while layering five optimization rounds, P0–P3 architectural prototypes, profile-guided optimization (PGO) + Fat LTO builds, and targeted stability/fidelity fixes.

---

## Architectural Optimizations

All architectural changes were implemented incrementally with strict A/B verification and unit/WARP regression tests:

### 1. GPU Submission, Bindless Root SRVs & `ExecuteIndirect` Batching (`victory-gpu`, `victory-shader`)
- **Bounds-Checked Bindless Root SRVs (`VICTORY_BINDLESS_ROOT_SRVS=1`, `95b980f`)**: Replaces single-view root SRV descriptor-table parameters with 32-bit `ResourceDescriptorHeap[user_data]` indices (`USER_ROOT_SRV_SLOT = 0x107`) while preserving 100% of upstream bounds checking (`291/291` `victory-shader` tests passing, zero TDRs).
- **Multi-Record `ExecuteIndirect` Data-Merge (`VICTORY_INDIRECT_DATA_MERGE=1`, `52da5c4`)**: Packs variable per-record bindings inside the existing indirect clamp pass (`DATA_BATCH_POOL`, 96 KiB pool; verified with WARP GPU test `warp_data_merge_packs_distinct_bindings_per_record`), cutting `ExecuteIndirect` calls by **69.4%** (`4,502 -> 1,379` cmds/frame in Series S Performance) and reducing `indirect` GPU time from `26.1 ms` to `23.2 ms`.
- **Zero-Copy Relaxed Format Casting (`VICTORY_RELAXED_ALIAS=1`, `3021ec5`)**: Uses `ID3D12Device10::CreateCommittedResource3` (`[R32_UINT, R9G9B9E5_SHAREDEXP, R32_FLOAT, R32_SINT]`) with shared `Arc<HostTexture>` state, eliminating `~82.6` alias copies/frame (`1.65 ms -> 0.00 ms` GPU) and saving `263–394 MiB` VRAM. *(Opt-in; disabled by default in the `RTX 4060 Laptop Optimized` and `-Recovery` profiles when prioritizing stability/commit headroom.)*
- **Smart Enhanced Barriers (`VICTORY_SMART_BARRIERS=1`, `cbb3c7b`, `5cbe39b`)**: Inspects `D3D12_BARRIER_GROUP` entries in `thin.rs` to drop redundant global `UAV_BARRIER(NULL)` calls on non-UAV transitions (**-74.2%** global UAV barriers: `840 -> 216`/frame), using corrected D3D12 UAV access bitmask checks (`0x10`).
- **Indirect Clamp Trailing Barrier Removal (`abf1fdb`)**: Drops the redundant trailing global UAV barrier at the end of `indirect::clamp()`.

### 2. CPU Submitting Thread & Memory Coherence (`victory-gpu`)
- **Split Prelude Recording (`VICTORY_SPLIT_PRELUDE=1`, `a12e252`)**: Computes sequential state-transition plans (`PreludePlan`) on the `submitting` thread without D3D12 calls and offloads D3D12 command-list recording to `victory-send` (`-4.2 to -5.5 ms` on `submitting`), retaining lifetimes via `Flight::preludes`.
- **Parallel Guard Thread (`VICTORY_GUARD_FIRST=1`, `VICTORY_GUARD_HOT=0`, `cbb3c7b`)**: Offloads `guard_ahead` (`MEM_MAPPED`) onto a dedicated P-core thread (`victory-guard`) running concurrently with `GetWriteWatch` (`victory-ask`) and `card_steps`. Setting `VICTORY_GUARD_HOT=0` cuts descriptor-heap scans by **50%** and `SEND_OWN` traffic by **35%**.
- **VAES + AVX2 Texture Digest (`826fc64`)**: Hardware-accelerated 4-lane 256-bit `_mm256_aesenc_epi128` digest in `texture::digest` (128 B/iteration + chained 2-round `MixColumns²` finalizer), cutting PGO execution counts by **80.5%** (`2.55B -> 497M`) and texture refreshes from `20–28 ms` to `11.8–15.2 ms/frame`.
- **`O(written)` Stale Planning & Merged Flush (`826fc64`, `a12e252`)**: `Copied::unseen` + fast `O(written)` path in `Shadow::plan_stale` / `watch::nothing_new_in`, merged `refresh_textures` inside `Batch::flush_all`, single-pass `refresh_front` / `copy_spans`, lock-free `land::Pool`, and elimination of `6,299` `LOCK XCHG`/frame in `State::early_textures`.
- **Write-Watch & Root-State Caching (`0f91055`)**: `MAPPING_EPOCH` + `AskCache` split/refusal cache in `watch.rs` (`asking the write watch` `11.0–12.2 ms -> 9.0–9.7 ms`), thread-local `card_steps::mapped()` page cache, and `BoundRootCache` root-parameter deduplication in `draw.rs` (`State::bind` PGO counts `2.36B -> 313M`).
- **Ordered `card_steps` & Prefetching (`a6b7c88`, `732ff42`, `5533088`, `73d8e72`)**: `O(log W)` writer index, batched `Slots::write` CBV updates (`7.8 -> 1.0 ms`), fixed `placed_read_on_cpu` / `blocked_by` ordering (`PLACED_READER` rejections `0.58–0.92 -> 0.00/frame`, `waiting for flights` `30–43 ms -> 0.0–0.2 ms`), `ask_first` prefetching of `card_steps` spans (`ask_more` fallbacks `6.9 -> 0.0/frame`), and omitting ~9,000 no-op `Step::Refresh` entries/frame.
- **Opt-In Generation Coherence (`VICTORY_COHERENCE_GEN=1`, `b211aa7`)**: Lock-free 64 KiB page / 4 MiB region coherence fast path (`+3.25% to +5.12%` in `--release`; kept opt-in/off by default in PGO `dist` builds where `nothing_new_in` is already faster).

### 3. 8 GB VRAM Residency & PGO Build Pipeline
- **8 GB WDDM Residency & DLSS-Scaled Targets (`e592c8a`, `c032e53`, `0f91055`)**: Dynamic render-target VRAM reserve scaling by DLSS mode, `default_window_card_mb` adjusted for WDDM 8 GB budgets (`>= 6.5 GiB` -> 15%, max `1,024 MiB`), and `VICTORY_CARD_WINDOWS_PERCENT=92`.
- **PGO + Fat LTO + Raptor Lake Native Builds (`a4d5b0f`, `3ae4d3b`, `1f6406c`)**: Added `--features pgo-gen` clean profile flushing before process exit, `-PgoProfile` support in `scripts/build-launcher.ps1`, Fat LTO (`codegen-units = 1`), `target-cpu=native` (with `-Portable` for `x86-64-v3`), and E-core affinity for background pipeline compiler threads.

---

## Graphics, Audio & Stability Improvements

### Graphics & Upscaling
- **Standalone NVIDIA Reflex Boost (`3ae4d3b`)**: Enforces low-latency pacing directly through Streamline when DLSS is enabled.
- **Descriptor-Generation Texture Publication (`88fa254`)**: Binds deferred texture publication to the exact descriptor generation captured at upload preparation, preventing slot-rewrite race conditions from pairing stale upload completions with newly written descriptors (`483` GPU unit tests passing).
- **Focused `RTX 4060 Laptop Optimized` Profile (`7c12c82`)**: Opt-in `-Profile 'RTX 4060 Laptop Optimized'` preset in `scripts/play-foxhound.ps1` configuring Series S output, DLSS Balanced, Reflex Boost, indirect data-merge, split preludes, and reduced startup memory reserves.
- **Opt-In DLSS Frame Generation (`1ebb955`)**: Validated Streamline `2.14.16` Frame Generation (`-FrameGen`) on top of the Series S profile (kept off by default for native-FPS benchmarking).

### Audio (`victory-hle`)
- **AVX2 + FMA Convolution DSP (`826fc64`)**: Vectorized 2048-point FFT butterflies and unrolled 2× complex MAC (`accumulate_spectrum_avx2`) in `dsp/convolve.rs`, removing `XDspSubmitCommand` and `Fft::run` from the CPU hot-path top 15.
- **Overlapping DSP Buffer Safety (`73997f4`)**: Safely copies overlapping input/output DSP buffers to avoid aliasing faults while preserving gain (`5/5` DSP unit tests passing).
- **XMA Telemetry (`6ecc4f8`)**: Added opt-in `VICTORY_XMA_TIMING=1` diagnostics for lock waits, decode duration, and thread pauses.

### Stability & Commit-Memory Protection (32 GiB Host)
- **Session Coordination & Pipeline Prioritization (`2ded052`, `1b246ca`)**: Cross-process Windows mutex and Job Object containment for pipeline workers, plus `victory warm --used` prioritization of previously used pipelines (`83,845` keys verified).
- **Indirect Clamp Pre-Warming & Safe Batch Reservation (`2159554`, `8c79aef`)**: `VICTORY_PREWARM_INDIRECT_CLAMPS=1` compiles internal auxiliary clamp shaders at device creation, and `open_batch` reserves destinations only after fallible shader/payload preparation succeeds.
- **Compact Scratch & Send Allocations (`6fc2617`, `1a1daae`)**: `VICTORY_COMPACT_SCRATCH=1` (256 KiB–4 MiB granular scratch reservations under memory pressure) and `VICTORY_COMPACT_SEND=1` (64 KiB rounding instead of power-of-two rounding on private send buffers, saving ~259.6 MiB on large requests).
- **Low-Memory & Startup Recovery Profiles (`f0b8efe`, `3be7291`, `a991ec3`)**: Added `-LowMemory` and `-Recovery` (`VICTORY_LATE_WAIT_LISTS=64`, reduced pipeline workers/pools) to allow reliable scene entry under tight Windows commit limits.

---

## Real-World Performance Benchmarks

All controlled benchmarks below were measured on the target **RTX 4060 Laptop 8 GB + i7-13620H + 32 GB DDR4** machine with **Frame Generation OFF** (unless explicitly noted), pre-warmed cache, and unmodified `game_scarlett_master.exe` (`v1.0.2.1`).

> **Historical Benchmarks vs. Currently Recommended Build:**  
> Sections **1–3** below record **historical milestone benchmarks** from earlier optimization rounds (`v0.8.2` -> Round 3 -> Round 5 -> `rtx4060-arch-exp`). Section **4** documents measurements on the **currently recommended stability/fidelity configuration** (`codex/rtx4060-stability` with `-Profile 'RTX 4060 Laptop Optimized'` and the `52e219e` descriptor-generation fix). Note that external runtime loading of BCPack tables (`VICTORY_BCPACK_TABLES`) replaces the purged built-in table file in the public repository.

### 1. Historical Progression: Stock `v0.8.2` to Round 3 + PGO (Series X, 1440p, DLSS Balanced, FG OFF)

| Run | Configuration | Native FPS | Mean Frame Time | Worst Frame | >100 ms Frames | Notes |
|---|---|---:|---:|---:|---:|---|
| Codex Baseline (`imagen-dlss`) | Stock `v0.8.2` (`x86-64-v3`) | **6.53 FPS** | 153.10 ms | 675.8 ms | 76.9 % | Active warmup, 1,636 MB phantom reserve, 29.5 ms `BEHIND_PLACED` stall |
| `ab-no-new-switches` | Round 1 `dist`, new switches OFF | **11.41 FPS** | 87.68 ms | 160.6 ms | 29.4 % | Prewarmed cache, 1,661 MB VRAM blocked |
| `opt-r2-02` | Round 2 `dist` (WDDM 8 GB windows, ordering fix) | **13.04 FPS** | 76.66 ms | 231.5 ms | 15.9 % | `0.00` `PLACED_READER` rejections; `waiting for flights` `30–43 ms -> 0.0–0.2 ms` |
| `opt-r3-pgo` (2-run avg) | Round 3 `dist` + Fresh PGO | **13.19 FPS** | **75.80 ms** | 206.1–280.0 ms | 17.9–18.0 % | Peak run **13.33 FPS (74.99 ms)** — **+102.0% vs stock `v0.8.2`** |

### 2. Strict Alternated A/B Verification — Round 5 Base vs Architectural Stack (`dist` + Fresh PGO, FG OFF, Heavy Scene ~3,740 Indirects)

*(Measured over 25 s warmup + 60 s continuous gameplay window per run, `Pend = 0`.)*

| Profile | Variant | Native FPS | Mean | Median | p95 | p99 (`1% low`) | >100 ms | Submitting CPU | VRAM Avg | Min Free Commit |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **Series S + DLSS Perf** *(3-run avg)* | Round 5 Base (`A`) | 13.34 | 74.96 ms | 74.5 ms | 99.3 ms | 129.9 ms (`7.70`) | 81.3 | 65.04 ms | 6,867 MiB | 2,472 MiB |
| **Series S + DLSS Perf** *(3-run avg)* | **Arch Stack (`B`)** | **14.99 (+12.34%)** | **66.73 ms** | **66.0 ms** | **96.4 ms** | **122.6 ms (`8.16`)** | **67.7** | **56.75 ms (-8.29 ms)** | **6,604 MiB (-263)** | **2,828 MiB (+356)** |
| **Series S + DLSS Balanced** | Round 5 Base (`A`) | 13.53 | 73.94 ms | 73.5 ms | 101.8 ms | 134.5 ms (`7.43`) | 95 | 64.09 ms | 6,969 MiB | 1,867 MiB |
| **Series S + DLSS Balanced** | **Arch Stack (`B`)** | **14.83 (+9.6%)** | **67.43 ms** | **66.5 ms** | **92.9 ms** | **118.0 ms (`8.47`)** | **46 (-51.6%)** | **57.09 ms (-7.00 ms)** | **6,668 MiB (-301)** | **2,318 MiB (+451)** |
| **Series X 1440p + DLSS Bal** | Round 5 Base (`A2`)* | 11.11 | 90.04 ms | 86.2 ms | 134.2 ms | 192.0 ms (`5.21`) | 236 | 63.28 ms | 7,930 MiB | 687 MiB |
| **Series X 1440p + DLSS Bal** | **Arch Stack (`B`)** | **11.67 (+5.0%)** | **85.65 ms** | **81.1 ms** | **125.7 ms** | **175.6 ms (`5.69`)** | 243 | **59.82 ms (-3.46 ms)** | **7,536 MiB (-394)** | **1,128 MiB (+441)** |

*\*Attempt 1 of Series X Round 5 Base hit `E_OUTOFMEMORY` during warmup; Arch Stack completed with zero crashes and `-394 MiB` lower VRAM usage. Earlier single-run peak prior to the heavy scene cut reached **15.42 FPS** in `r5-ss-perf`.*

### 3. Asynchronous GPU Command Profiling (`VICTORY_GPU_TIMING=async`, Series S + DLSS Performance)

| GPU Category | P0 Baseline (`p0-ss-perf2`) | Full Arch Stack (`p3b-gpu-full`) | Delta |
|---|---:|---:|---:|
| **Total GPU Frame Time** | **44.6 ms** | **39.9 ms** | **-4.7 ms (-10.5%)** |
| `ExecuteIndirect` | 26.1 ms (`4,502` cmds) | **23.2 ms (`1,379` cmds)** | **-2.9 ms (-11.1%), -69.4% calls** |
| `alias copy` (`R32_UINT -> R9G9B9E5`) | 1.65 ms (`82.6` cmds) | **0.00 ms (`0` cmds)** | **-1.65 ms (-100%, 59/59 zero-copy)** |
| Global Title UAV Barriers / Frame | 840 | **216** | **-74.2%** |
| Top Mesh Family `fd08d25a` | 2.69 ms (`40` cmds) | **1.01 ms (`3` cmds)** | **-62.5%** |

### 4. Currently Recommended Configuration & Opt-In Frame Generation Trials (Series S, DLSS Balanced)
- **Historical Playable Interactive Baseline (local `73997f4` / public `2d7586a`)**: `12.03 FPS` across the initial 4,000+ draw loading minute (`58.53 s`, `704` frames), reaching up to `13.8–14.8 FPS` in steady scenes (`4,004–4,141` draws/frame).
- **Current Recommended Stability Candidate (`codex/rtx4060-stability`, `52e219e` [local `88fa254`], `RTX 4060 Laptop Optimized`, FG OFF)**: `11.22 FPS` in the initial 4,000+ draw window (`59.20 s`, `664` frames, worst `300.9 ms`, zero intervals `>400 ms`; note that this single un-synchronized window does not isolate per-commit deltas and still requires synchronized visual validation of the descriptor-generation fix).
- **Opt-In DLSS Frame Generation (`c24c183` [local `1ebb955`], `VICTORY_FRAMEGEN=1`)**: **12.02 native FPS -> 23.14 presented FPS** (`713` native frames + `660` generated frames = `1,373` presented frames in `59.34 s`, Streamline status `0x0`).

---

## Branches, Tags & Commit Hash Correspondence

To keep the public repository free of personal paths and non-GPL binary tables (`bcpack-tables.bin`), commit history was rewritten cleanly for publication.

### Public Branches (All Compilable Without Proprietary Files)
- **`codex/rtx4060-stability`** *(default)*: Latest stability, audio DSP, descriptor-generation, `RTX 4060 Laptop Optimized` profile, CI, and external `VICTORY_BCPACK_TABLES` loader.
- **`rtx4060-gemini-round2`**: Experimental Round 2 branch starting from the latest verified stability baseline.
- **`rtx4060-arch-exp`**: P0–P3 architectural prototypes (Bindless Root SRVs, `ExecuteIndirect` data-merge, Relaxed Format Casting, Split Preludes) + external `VICTORY_BCPACK_TABLES` adaptation.
- **`rtx4060-laptop`**: Rounds 1–5 CPU/GPU/WDDM 8 GB optimizations + external `VICTORY_BCPACK_TABLES` adaptation.
- **`main`**: Upstream `v0.8.2` base adapted for external `VICTORY_BCPACK_TABLES` loading.

### Historical Tags (Non-Compilable Snapshots)
The following tags are preserved as **historical reference points** from before `VICTORY_BCPACK_TABLES` externalization. Because `bcpack-tables.bin` was purged from all reachable history, these tags do **not** compile directly (`Tables::builtin()` still references `include_bytes!("bcpack-tables.bin")`):
- `v0.2.0-pre.3`, `v0.2.0-pre.4`, `v0.2.0-pre.5`, `v0.8`, `v0.8.1`, `v0.8.2`
- `playable-73997f4` (public `2d7586a`, local `73997f4`)
- `backup-pre-gemini-round2` (public `9241f50`, local `64d1294`)

### Key Commit Correspondence (Local Development -> Public Repository)

| Milestone | Local Historical Hash | Public Anonymized Hash |
|---|---|---|
| Upstream `v0.8.2` base (`main`) | `7281175` | `36d9858` *(adapted on `main`)* |
| Round 5 completion (`rtx4060-laptop`) | `dbbc362` | `82e3542` *(adapted on `rtx4060-laptop`)* |
| P0–P3 Arch prototypes (`rtx4060-arch-exp`) | `4ba8d26` | `74bca03` *(adapted on `rtx4060-arch-exp`)* |
| Restored playable build (`playable-73997f4`) | `73997f4` | `2d7586a` |
| Descriptor-generation fix | `88fa254` | `52e219e` |
| Pre-Round-2 backup (`backup-pre-gemini-round2`) | `64d1294` | `9241f50` |

---

## Tested Hardware & Environment

### Primary Target System (Laptop)
- **CPU**: Intel Core i7-13620H (Raptor Lake — 6 P-cores / 12 threads + 4 E-cores / 4 threads = 16 logical processors; AVX2, FMA, VAES, SHA, BMI2, AVX-VNNI)
- **GPU**: NVIDIA GeForce RTX 4060 Laptop GPU (Ada Lovelace — 24 SMs, 3,072 CUDA cores, 8,188 MiB GDDR6 VRAM, 256 GB/s, Wave32, NVIDIA driver `610.88` / `32.0.16.1088`)
- **Memory**: 32 GB DDR4 (`31.63 GiB` usable) + Windows-managed page file (`~47+ GB` commit headroom recommended)
- **OS & Toolchain**: Windows 11 x64, Rust `1.98.1` (`x86_64-pc-windows-msvc`), LLVM tools (`llvm-profdata.exe`), Visual Studio 2022 Build Tools (`VCTools`), .NET Framework 4 `csc.exe`
- **External Upscaling SDK**: NVIDIA Streamline SDK `v2.14.16` (`ngx=310.9.16`, user-downloaded; not included in repo)

### Upstream Reference Hardware
- Upstream `readmet3xt-lab/foxhound` baselines were tuned on **AMD Ryzen 7 7800X3D + NVIDIA RTX 4070 SUPER 12 GB + 32 GB RAM** (Windows 11, Series X 1440p, DLSS Quality). See [docs/findings.md](docs/findings.md).

---

## Build & Usage Instructions

### Prerequisites
1. **Tools**:
   - [Git](https://git-scm.com/)
   - [Rust](https://rustup.rs/) (toolchain is pinned in [rust-toolchain.toml](rust-toolchain.toml))
   - **Visual Studio 2022 Build Tools** with the *Desktop development with C++* (`VCTools`) workload and a Windows 10/11 SDK
   - *.NET Framework 4* `csc.exe` (included out of the box on Windows 10/11 for `Foxhound.exe`)
2. **Your Own Game Dump** (Xbox Series build `v1.0.2.1` containing `game_scarlett_master.exe`), kept **outside** this repository.
3. **BCPack Constant Tables (External Runtime Requirement)**:
   BCPack texture-format constant tables (`bcpack-tables.bin`, ~78 KB) are **not** shipped in this repository. Provide your own copy outside the repository and point `VICTORY_BCPACK_TABLES` to it at runtime:
   ```powershell
   [Environment]::SetEnvironmentVariable('VICTORY_BCPACK_TABLES', 'C:\path\to\bcpack-tables.bin', 'User')
   ```
   Without `VICTORY_BCPACK_TABLES`, the project compiles and runs, but BCPack-compressed DirectStorage textures will not be decoded.
4. **NVIDIA Streamline SDK (Optional, for DLSS / Reflex / Frame Generation)**:
   Download `streamline-sdk-v2.14.16.zip` from [NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline/releases), extract it **outside** the repository, and set:
   ```powershell
   [Environment]::SetEnvironmentVariable('VICTORY_STREAMLINE_DIR', 'C:\path\to\streamline-sdk-v2.14.16\bin\x64', 'User')
   ```
5. **Local Path Config (`victory.toml`)**:
   Copy [victory.example.toml](victory.example.toml) to `victory.toml` (git-ignored) and set `game_dir` (and optionally `cache_dir` on a drive with >= 10 GB free):
   ```toml
   [paths]
   game_dir = 'D:\Games\MyDump'
   cache_dir = 'D:\FoxhoundCache'
   ```

### Build Commands
- **Standard Release build**:
  ```powershell
  cargo build --release --locked -p victory
  ```
- **Diagnostics build** (frame timelines, captures, `VICTORY_GPU_TIMING=async`):
  ```powershell
  cargo build --locked --profile diag -p victory --features diagnostics
  ```
- **Packaged `dist` build (`Foxhound.exe` + `victory.exe`, Fat LTO, `codegen-units=1`)**:
  ```powershell
  # Optimized for the local CPU (native ISA, e.g. Raptor Lake AVX2/VAES/FMA):
  .\scripts\build-launcher.ps1 -Package

  # Portable x86-64-v3 build for sharing across PCs:
  .\scripts\build-launcher.ps1 -Package -Portable

  # Optional PGO-guided build using an existing merged .profdata file:
  .\scripts\build-launcher.ps1 -Package -PgoProfile target\pgo-data-arch\merged.profdata
  ```
  Packaged binaries are written to `target\foxhound-windows-x64\` (git-ignored).
- **Asset Policy Check** (verifies no proprietary assets, binaries, or embedded payloads exist in tracked files):
  ```powershell
  cargo xtask policy
  ```

### Running
- **Recommended RTX 4060 Laptop profile (Series S, DLSS Balanced, Reflex Boost, FG OFF)**:
  ```powershell
  .\scripts\play-foxhound.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe' -Profile 'RTX 4060 Laptop Optimized'
  ```
- **Optional DLSS Frame Generation trial**:
  ```powershell
  .\scripts\play-foxhound.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe' -Profile 'RTX 4060 Laptop Optimized' -FrameGen
  ```
- **Low-memory / startup recovery mode** (if Windows commit headroom is constrained):
  ```powershell
  .\scripts\play-foxhound.ps1 -Exe 'D:\Games\MyDump\game_scarlett_master.exe' -Profile 'RTX 4060 Laptop Optimized' -Recovery
  ```
- Or launch `Foxhound.exe` from `target\foxhound-windows-x64\` for the graphical settings UI (`F1` toggles the in-game settings overlay).

---

## Known Issues

- **Native 30 FPS (33.33 ms) is not yet reached on 8 GB / laptop hardware**: Both CPU `submitting` (`~56.8 ms` in Series S Perf) and active GPU (`~39.9 ms`) remain above the `33.33 ms` budget in heavy scenes (~3,740 `ExecuteIndirect` draws, `~1,079` compute dispatches).
- **Windows Commit-Memory Pressure on 32 GB Systems**: The title + layer can commit ~47+ GB of virtual memory; keep a Windows-managed page file (or >= 52 GB RAM + page file combined). Use `-LowMemory` or `-Recovery` (`VICTORY_LATE_WAIT_LISTS=64`) if startup allocations fail with `0x8007000E`.
- **Visual & Lighting Limitations**:
  - **No ray tracing**: Hardware/compute RT (`VICTORY_BVH_BUILDER=1`) is disabled; an ambient/specular approximation is used, and water reflects the sky only.
  - **Intermittent texture / color artifacts**: Occasional texture pop-in, flicker, or incorrect tints on ground/vehicles/faces under heavy streaming pressure (the `88fa254` descriptor-generation fix and `Kin::Moved`/`Kin::Sized` retention paths are still under visual validation).
  - **In-world phone video screens**: Can appear black or overly dim in bright scenes.
  - **Left-out passes**: Heat-haze / in-scattering and decal-heap defragmentation remain excluded (`VICTORY_LEAVE_OUT`).
- **Audio**: Stereo and 512-frame DSP convolution streams remain silent (mono 1024-frame convolutions work); intermittent radio distortion is still under investigation (`VICTORY_XMA_TIMING=1`).
- **Frame Generation Input Latency**: Opt-in DLSS Frame Generation improves visual smoothness (`~23.14` presented FPS) with a slight perceived increase in controller latency (unmeasured instrumentally).
- **First-Run Shader/Pipeline Stutter**: Unseen scenes compile PSOs on first visit until cached by `victory warm --used`.

---

## Future Goals (`rtx4060-gemini-round2`)

The next optimization wave (`rtx4060-gemini-round2`) targets closing the remaining gap toward a native **30 FPS (`<= 33.33 ms`)** baseline without sacrificing fidelity:

1. **CPU Coherence Overhaul (`~56.8 ms -> <28 ms`)**:
   - Replace full-region mirror refreshes (e.g., the 174 MiB heap refreshed ~21×/frame) with producer-driven dirty-page indexing (`CPU -> GPU` without sweeping `GetWriteWatch` over hundreds of MB, and `GPU -> CPU` via UAV write bitmaps instead of hundreds of GPU compare passes).
   - Deduplicate equivalent refresh requests prior to batching while preserving barrier/fence ordering.
   - Evaluate persistent shared / ReBAR (`CUSTOM_HEAP`) placement for read-mostly geometry buffers.
2. **GPU Indirect & Compute Specialization (`~39.9 ms -> <30 ms`)**:
   - Workgroup-level Multi-Draw / cohort merging for the remaining `~1,379` `ExecuteIndirect` mesh draws (`23.2 ms`).
   - P2 Wave64 -> Wave32 semantic specialization in `victory-shader` for the top 5–10 compute dispatches (`11.2 ms`) to reduce LDS barriers and register pressure.
3. **Visual & Audio Fidelity Verification**:
   - Validate `88fa254` descriptor-generation binding in synchronized in-game runs, isolate `VICTORY_KEEP_SHOWN` / `VICTORY_ORDER_INDIRECT_TEXTURE_BARRIERS` effects, and trace XMA/XAudio2 radio distortion with Windows Performance Recorder.
4. **Adaptive Memory Flight Control**:
   - Implement dynamic `VICTORY_PRESSURE_FLIGHTS` throttling (`64` / `24` flight limits when commit margin tightens, restoring `256` when headroom recovers) to remove the need for manual `-Recovery` launches.

---

## Original Developer Credits & Acknowledgments

This project stands on the work of the upstream **VIctory** and **foxhound** communities:

- **[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)**: Direct upstream fork (`v0.8.2`), RTX/DLSS/Streamline integration, Reflex, launcher, shader/pipeline warmup, and stability/perf work.
- **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** and its contributors: Original Xbox Series compatibility layer (loader, HLE runtime services, D3D12 backend, and GFX10-to-DXIL shader recompiler).
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** and contributors (including BC7 rotation fix and dynamic descriptor slot fixes).
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**: Submission pipeline, write guards, relay, and core performance foundations.
- **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**: Base fork for foxhound.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: Native 1440p output, Series X FidelityFX path, ray tracing fixes.
- **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**: Light estimate, constants-heap / renderer ports, texture upload ordering, frame rate switching.
- **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** and ported contributors: Yve (audio DSP convolution), qlfu, Ethan Anderson, Wiktorxd-1, 0xkn0wh3r3, harrisotiropoulos-jpg, mint17, BE29ZZ, ToolxMaster, Miquella135, adrianmjim, Robotniq, Capt-Speed, henriazz10, shawn.
- **Additional upstream contributors & forks**: [FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY), [myokex/victory-amd](https://github.com/myokex/victory-amd) (Spexivus, joroyt, tightfall), Joshua Odom, Geckomacabre, cxy0072019-sketch, Ahyildiz, lichenlang89 (`CuteBooty/victory-8gb`), LucaruluDev, Dastano, Grein, kc01-8, DoubleGhosty, kibagami-nc, Jineggegg, tv7, Dilim0n, Ingenioeren, hatefulpineapple, openragee, edsuuu, MrEjecutor, JokerAttack.
- **[XCL](https://github.com/ivall/xcl)** (`GPL-2.0-only`): Referenced for title behavior; no code copied.
- **NVIDIA Streamline, DLSS, and Reflex**: Owned by NVIDIA and loaded dynamically at runtime from user-supplied binaries.
- **Upstream AI tooling**: Portions of upstream foxhound were written with [Claude Code](https://claude.com/claude-code).
- **RTX 4060 Laptop Optimization Fork**: Developed collaboratively with **OpenAI Codex** (benchmarking framework, stability/memory/recovery rollout, DSP overlap fix, descriptor-generation fix, and graphics profile) and **Google Gemini** (Rounds 1–5 + P0–P3 architectural optimizations, PGO pipeline, VAES/AVX2+FMA vectorization, Relaxed Format Casting, Bindless Root SRVs & `ExecuteIndirect` data-merge, and Split Preludes).

---

## License & Copyright

- **License**: **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** — see [LICENSE](LICENSE) (Copyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>; original copyright and attribution notices of `VIctory`, `foxhound`, and all contributors are preserved).
- **Asset Policy**: Strictly **no exceptions** — no proprietary game files, shaders, binaries, or `bcpack-tables*` files are shipped in this repository (enforced by `cargo xtask policy` and [docs/asset-policy.md](docs/asset-policy.md)). External runtime dependencies (`VICTORY_BCPACK_TABLES`, NVIDIA Streamline SDK, and user-supplied game files) must be provided by the user outside the repository.
- **Warranty Disclaimer**: Provided **AS IS**, without warranty of any kind, as set forth in [LICENSE](LICENSE). Nothing in this repository constitutes legal advice.
