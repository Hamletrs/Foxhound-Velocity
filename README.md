<p align="center">
  <img src="branding/foxhound-velocity-banner.png" alt="Foxhound Velocity — Performance. Precision. Stability." width="100%" />
</p>

<p align="center">
  <img src="branding/foxhound-velocity-horizontal.svg" alt="Foxhound Velocity Logo" width="520" />
</p>

<p align="center">
  <strong>Performance. Precision. Stability.</strong><br/>
  <em>Performance-focused Foxhound fork designed to improve graphics accuracy, frame pacing, and hardware efficiency.</em>
</p>

<p align="center">
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/releases/latest"><img src="https://img.shields.io/github/v/release/Hamletrs/Foxhound-Velocity?include_prereleases&style=for-the-badge&color=00A8FF&label=Release" alt="Latest Release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Hamletrs/Foxhound-Velocity?style=for-the-badge&color=2563EB&label=License" alt="License" /></a>
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Hamletrs/Foxhound-Velocity/ci.yml?branch=codex%2Frtx4060-stability&style=for-the-badge&label=CI" alt="CI Status" /></a>
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/releases"><img src="https://img.shields.io/github/downloads/Hamletrs/Foxhound-Velocity/total?style=for-the-badge&color=00A8FF&label=Downloads" alt="Downloads" /></a>
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/stargazers"><img src="https://img.shields.io/github/stars/Hamletrs/Foxhound-Velocity?style=for-the-badge&color=2563EB&label=Stars" alt="Stars" /></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-0B0F14?style=for-the-badge&labelColor=111822&color=00A8FF" alt="Platform Windows x64" />
</p>

<p align="center">
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/releases/latest"><strong>⬇ Download Latest Experimental Preview (v0.1.0 — Windows x64)</strong></a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <strong>English</strong> · <a href="README.es.md">Español</a>
</p>

---

### At a Glance

| Aspect | Summary |
|---|---|
| **Project Identity** | Independent fork of [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound) (`v0.8.2` base, originally forked from [Marvisak/VIctory](https://github.com/Marvisak/VIctory)), tuned initially for **NVIDIA Ada Lovelace** GPUs and **Intel Raptor Lake** CPUs with portable `x86-64-v3` builds for broader hardware compatibility. |
| **Current Status** | **Experimental Preview (`v0.1.0`)** — active development toward native 20 / 25 / 30 FPS milestones; not yet at stable 30 FPS in heavy scenes, and visual/streaming edge cases remain. |
| **Target Hardware** | Profiled on **NVIDIA GeForce RTX 4060 Laptop GPU (8 GB GDDR6)** + **Intel Core i7-13620H** (32 GB DDR4, Windows 11 x64). |
| **Performance** | Historical Round 3–5 & Arch prototypes measured **+102% native FPS** in Series X (`6.53 -> 13.19 FPS`) and **+12.34% (`13.34 -> 14.99 FPS`)** in Series S DLSS Performance A/B; opt-in DLSS Frame Generation reached **23.14 presented FPS** (`12.02` native). |
| **Default Branch** | `codex/rtx4060-stability` (all 5 public branches compile cleanly without proprietary files; external `VICTORY_BCPACK_TABLES` required at runtime for BCPack textures). |

> **Modified Derivative Work Notice (GNU GPLv3 §5):**  
> This repository is a modified version of `readmet3xt-lab/foxhound` (`v0.8.2`), updated through December 2026 and rebranded as **Foxhound Velocity**. In accordance with the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**, all modified source code in this repository is licensed under `GPL-3.0-or-later` (see [LICENSE](LICENSE)).

> **Asset Policy & Legal Notice — No Proprietary Files Included:**  
> **This repository and its releases contain no proprietary game files, executables, shaders, textures, audio, keys, decryption tools, BCPack constant tables, or screenshots.** You must supply your own legally obtained copy of the title (`game_scarlett_master.exe` Xbox Series build `v1.0.2.1`), external BCPack tables (`VICTORY_BCPACK_TABLES`), and optional NVIDIA Streamline SDK outside the repository. Not affiliated with or endorsed by the title's developer/publisher, Microsoft/Xbox, NVIDIA, or AMD. See [docs/asset-policy.md](docs/asset-policy.md).

---

## Table of Contents

1. [Project Description](#project-description)
2. [Summary of Optimizations](#summary-of-optimizations)
3. [Real-World Performance Comparisons](#real-world-performance-comparisons)
4. [Tested Hardware & Environment](#tested-hardware--environment)
5. [Requirements & Installation](#requirements--installation)
6. [Known Issues](#known-issues)
7. [Roadmap](#roadmap)
8. [Changelog](#changelog)
9. [Branches, Tags & Commit Hash Correspondence](#branches-tags--commit-hash-correspondence)
10. [Contributing](#contributing)
11. [Original Developer Credits & Acknowledgments](#original-developer-credits--acknowledgments)
12. [License & Copyright](#license--copyright)

---

## Project Description

Running an Xbox Series title natively through a Direct3D 12 + DXIL translation layer on **8 GB VRAM / 32 GB RAM laptops** exposes critical bottlenecks that do not appear on 12 GB+ desktop GPUs:

- **WDDM 8 GB VRAM saturation (~6.85–7.18 GiB usable budget)** spilling geometry/window buffers over PCIe Gen4 x8.
- **CPU `submitting` thread stalls** from mirror-copy coherence (`GetWriteWatch`, full-heap shadow refreshes, `card_steps` planning, synchronous `ask_more` fallbacks).
- **Fragmented `ExecuteIndirect` draws** (~3,700–4,500 commands/frame) under-occupying 24 Ada Lovelace SMs due to per-draw binding changes.
- **32 GiB host commit pressure** causing `E_OUTOFMEMORY` (`0x8007000E`) and device hangs during scene loading.

**Foxhound Velocity** preserves upstream Foxhound's runtime architecture and strict asset policy while adding five optimization rounds, P0–P3 architectural prototypes, portable `x86-64-v3` + PGO + Fat LTO packaging, a refreshed dark/electric-blue launcher (`Foxhound.exe`) with the **`RTX 4060 Laptop Optimized`** profile, and external runtime BCPack table loading.

---

## Summary of Optimizations

### GPU Submission & Shader Pipeline (`victory-gpu`, `victory-shader`)
- **Bounds-Checked Bindless Root SRVs (`VICTORY_BINDLESS_ROOT_SRVS=1`)**: Moves single-view root SRVs to `ResourceDescriptorHeap[user_data]` (`USER_ROOT_SRV_SLOT = 0x107`) while preserving 100% of bounds checks (`291/291` `victory-shader` tests passing, zero TDRs).
- **Multi-Record `ExecuteIndirect` Data-Merge (`VICTORY_INDIRECT_DATA_MERGE=1`)**: Packs per-record variable bindings inside the existing indirect clamp pass (`DATA_BATCH_POOL`), cutting `ExecuteIndirect` calls by **-69.4%** (`4,502 -> 1,379` cmds/frame) and `indirect` GPU time (`26.1 -> 23.2 ms`).
- **Smart Enhanced Barriers (`VICTORY_SMART_BARRIERS=1`)**: Inspects `D3D12_BARRIER_GROUP` entries with corrected UAV access bitmask checks (`0x10`) to eliminate **-74.2%** redundant global UAV barriers (`840 -> 216`/frame).
- **Zero-Copy Relaxed Format Casting (`VICTORY_RELAXED_ALIAS=1`)**: `ID3D12Device10::CreateCommittedResource3` casting (`R32_UINT <-> R9G9B9E5_SHAREDEXP`), eliminating `~82.6` alias copies/frame (`1.65 -> 0.00 ms` GPU) and saving `263–394 MiB` VRAM *(disabled by default in `RTX 4060 Laptop Optimized` / `-Recovery` profiles for stability)*.

### CPU Coherence, Audio DSP & Stability (`victory-gpu`, `victory-hle`)
- **Split Prelude Recording (`VICTORY_SPLIT_PRELUDE=1`)** & **Parallel Guard Thread (`VICTORY_GUARD_FIRST=1`, `VICTORY_GUARD_HOT=0`)**: Offloads D3D12 prelude recording to `victory-send` (`-4.2 to -5.5 ms`) and `guard_ahead` to a dedicated P-core thread.
- **VAES + AVX2 Texture Digest**: Runtime CPUID-dispatched `_mm256_aesenc_epi128` hashing (`-80.5%` PGO counts, texture refreshes `20–28 -> 11.8–15.2 ms/frame`).
- **`AskCache`, `BoundRootCache` & `O(log W)` `card_steps`**: Eliminates synchronous `ask_more` fallbacks (`6.9 -> 0.0/frame`) and `PLACED_READER` rejections (`0.58–0.92 -> 0.00/frame`).
- **Descriptor-Generation Texture Publication (`52e219e`)**: Binds deferred texture publication to the upload's exact descriptor generation (`483` GPU unit tests passing).
- **Audio DSP**: AVX2+FMA 2048-point convolution FFT and overlapping buffer safety (`2d7586a`, `5/5` DSP tests passing).
- **8 GB / 32 GiB Memory Protection**: Portable `x86-64-v3` + PGO + Fat LTO builds, E-core compiler affinity, compact scratch/send allocations, and `RTX 4060 Laptop Optimized` / `-Recovery` profiles.

---

## Real-World Performance Comparisons

> **Important Distinctions:**  
> 1. **Native FPS vs. Frame Generation:** All tables below report **native rendered FPS** with Frame Generation **OFF**, except where DLSS Frame Generation (`presented FPS`) is explicitly labeled.  
> 2. **Historical Benchmarks vs. Current Preview:** Sections **1–3** are historical round benchmarks (`target-cpu=native`). Section **4** covers the current `codex/rtx4060-stability` candidate and `v0.1.0` portable preview boot/menu validation — historical numbers are **not** guaranteed performance figures for `v0.1.0`.

### 1. Historical Progression: Stock `v0.8.2` to Round 3 + PGO (Series X, 1440p, DLSS Balanced, FG OFF)

| Run | Configuration | Native FPS | Mean Frame Time | Worst Frame | >100 ms Frames |
|---|---|---:|---:|---:|---:|
| Codex Baseline (`imagen-dlss`) | Stock `v0.8.2` (`x86-64-v3`) | **6.53 FPS** | 153.10 ms | 675.8 ms | 76.9 % |
| `ab-no-new-switches` | Round 1 `dist`, new switches OFF | **11.41 FPS** | 87.68 ms | 160.6 ms | 29.4 % |
| `opt-r2-02` | Round 2 `dist` (WDDM 8 GB windows) | **13.04 FPS** | 76.66 ms | 231.5 ms | 15.9 % |
| `opt-r3-pgo` (2-run avg) | Round 3 `dist` + Fresh PGO | **13.19 FPS** | **75.80 ms** | 206.1–280.0 ms | 17.9–18.0 % |

### 2. Historical Strict A/B: Round 5 vs. Arch Stack (`dist` + PGO, FG OFF, ~3,740 Indirects)

| Profile | Variant | Native FPS | Mean | p95 | `1% low` | Submitting CPU | VRAM Avg |
|---|---|---:|---:|---:|---:|---:|---:|
| **Series S + DLSS Perf** *(3-run avg)* | Round 5 Base (`A`) | 13.34 | 74.96 ms | 99.3 ms | 7.70 FPS | 65.04 ms | 6,867 MiB |
| **Series S + DLSS Perf** *(3-run avg)* | **Arch Stack (`B`)** | **14.99 (+12.34%)** | **66.73 ms** | **96.4 ms** | **8.16 FPS** | **56.75 ms** | **6,604 MiB** |
| **Series S + DLSS Balanced** | Round 5 Base (`A`) | 13.53 | 73.94 ms | 101.8 ms | 7.43 FPS | 64.09 ms | 6,969 MiB |
| **Series S + DLSS Balanced** | **Arch Stack (`B`)** | **14.83 (+9.6%)** | **67.43 ms** | **92.9 ms** | **8.47 FPS** | **57.09 ms** | **6,668 MiB** |
| **Series X 1440p + DLSS Bal** | Round 5 Base (`A2`) | 11.11 | 90.04 ms | 134.2 ms | 5.21 FPS | 63.28 ms | 7,930 MiB |
| **Series X 1440p + DLSS Bal** | **Arch Stack (`B`)** | **11.67 (+5.0%)** | **85.65 ms** | **125.7 ms** | **5.69 FPS** | **59.82 ms** | **7,536 MiB** |

### 3. Historical GPU Profiling (`VICTORY_GPU_TIMING=async`, Series S Perf)
- **Total GPU frame time:** `44.6 ms -> 39.9 ms` (`-10.5%`)
- **`ExecuteIndirect`:** `26.1 ms (4,502 cmds) -> 23.2 ms (1,379 cmds)` (`-69.4%` calls)
- **`alias copy`:** `1.65 ms (82.6 cmds) -> 0.00 ms (0 cmds)`
- **Global UAV barriers:** `840 -> 216`/frame (`-74.2%`)

### 4. Current Recommended Candidate & `v0.1.0-preview` Validation (Series S, DLSS Balanced)
- **Playable Interactive Baseline (`2d7586a` [local `73997f4`], FG OFF)**: `12.03` native FPS during initial 4,000+ draw loading minute, up to `13.8–14.8` native FPS in steady scenes.
- **Recommended Stability Candidate (`52e219e` [local `88fa254`], `RTX 4060 Laptop Optimized`, FG OFF)**: `11.22` native FPS in initial 4,000+ draw window (worst `300.9 ms`, zero intervals `>400 ms`).
- **Opt-In DLSS Frame Generation (`c24c183` [local `1ebb955`], `VICTORY_FRAMEGEN=1`)**: **12.02 native FPS -> 23.14 presented FPS** (`660` generated frames in `59.34 s`, Streamline status `0x0`).
- **`v0.1.0 — Experimental Preview` Portable Build Validation**: Boot/menu test confirmed clean startup, cache reuse (`83,846` pipelines / `19,131` shaders), steady `33.3 ms` boot/menu pacing (`0` frames `>50 ms` post-load), and `0` errors/OOMs *(boot/menu validation only; not a heavy-scene gameplay benchmark)*.

---

## Tested Hardware & Environment

- **Primary Target Laptop:** Intel Core i7-13620H (Raptor Lake, 6P+4E / 16 threads, AVX2/FMA/VAES), NVIDIA GeForce RTX 4060 Laptop GPU (8,188 MiB GDDR6, 24 SMs, Driver `610.88`), 32 GB DDR4 (`31.63 GiB` usable), Windows 11 x64.
- **Upstream Reference:** AMD Ryzen 7 7800X3D + NVIDIA RTX 4070 SUPER 12 GB + 32 GB RAM (Windows 11, Series X 1440p). See [docs/findings.md](docs/findings.md).

---

## Requirements & Installation

### Option A: Ready-to-Run Release (`v0.1.0 — Experimental Preview`)
1. Download **`foxhound-windows-x64.zip`** from [**Releases**](https://github.com/Hamletrs/Foxhound-Velocity/releases/latest) and verify its SHA-256 checksum. Extract `Foxhound.exe`, `victory.exe`, `LICENSE`, and `README.txt` together.
2. **Your Own Game Dump**: Keep your own legally obtained copy (`game_scarlett_master.exe`, Xbox Series build `v1.0.2.1`) outside the repository.
3. **BCPack Constant Tables (External Runtime Requirement)**: Not shipped in this repository. Point `VICTORY_BCPACK_TABLES` to your external `bcpack-tables.bin`:
   ```powershell
   [Environment]::SetEnvironmentVariable('VICTORY_BCPACK_TABLES', 'C:\path\to\bcpack-tables.bin', 'User')
   ```
4. **NVIDIA Streamline SDK (Optional, for DLSS / Reflex / Frame Generation)**: Download `streamline-sdk-v2.14.16.zip` from [NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline/releases), extract it externally, and select its `bin\x64` folder in `Foxhound.exe` (or set `VICTORY_STREAMLINE_DIR`).
5. **Launch**: Run `Foxhound.exe`, confirm **Tuning profile → `RTX 4060 Laptop Optimized`**, choose a cache folder on a drive with >= 10 GB free, and press **Play** (requires Windows 11 x64 or Windows 10 22H2 + D3D12 Agility SDK, AVX2 CPU, and Windows-managed page file with >= 52 GB combined RAM + page file).

### Option B: Build from Source
```powershell
git clone https://github.com/Hamletrs/Foxhound-Velocity
cd Foxhound-Velocity
cargo xtask policy
cargo build --release --locked -p victory
.\scripts\build-launcher.ps1 -Package -Portable
```

---

## Known Issues

- **Native 30 FPS (`<= 33.33 ms`) is not yet reached** on 8 GB VRAM / laptop hardware (`~56.8 ms` CPU `submitting` + `~39.9 ms` GPU in heavy scenes).
- **32 GB Windows Commit Pressure**: Heavy loading can commit ~47+ GB virtual memory; keep Windows-managed paging enabled and use `RTX 4060 Laptop Optimized` or `Low-memory Recovery` (`-Recovery`) if `0x8007000E` occurs.
- **Visual & Audio Limitations**: No ray tracing (ambient/specular estimate; sky-only water reflections), occasional texture pop-in/tinting under streaming pressure, dark/black in-world phone video screens in bright rooms, silent stereo/512-frame DSP streams, and intermittent radio distortion under investigation.
- **Frame Generation Input Latency**: Opt-in DLSS Frame Generation increases visual smoothness at the cost of slight perceived input delay.
- **First-Run PSO Stutter**: Unseen scenes compile pipelines on first visit until cached by `victory warm --used`.

---

## Roadmap

See [ROADMAP.md](ROADMAP.md) for full technical details:
- **20 FPS native** (intermediate) -> **25 FPS native** (advanced) -> **30 FPS native (`<= 33.33 ms`)** (final).
- CPU coherence overhaul (producer-driven dirty-page indexing, `CUSTOM_HEAP`/ReBAR evaluation), Workgroup Multi-Draw / Wave64->Wave32 specialization, flicker/streaming fixes, XMA/XAudio2 audio tracing, adaptive `VICTORY_PRESSURE_FLIGHTS`, and broader GPU compatibility.

---

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for the complete version history and release naming scheme (`v0.1.0` Experimental Preview -> `v0.1.1` Maintenance -> `v0.2.0` Architectural -> `v0.3.0` Experimental -> `v1.0.0` Stable).

---

## Branches, Tags & Commit Hash Correspondence

- **Compilable Public Branches**: `codex/rtx4060-stability` *(default)*, `rtx4060-gemini-round2`, `rtx4060-arch-exp`, `rtx4060-laptop`, `main`.
- **Historical Tags** *(pre-`VICTORY_BCPACK_TABLES` snapshots; non-compilable directly without external loader backport)*: `v0.2.0-pre.3`..`v0.8.2`, `playable-73997f4` (public `2d7586a`), `backup-pre-gemini-round2` (public `9241f50`).

| Milestone | Local Historical Hash | Public Anonymized Hash |
|---|---|---|
| Upstream `v0.8.2` base (`main`) | `7281175` | `36d9858` *(adapted on `main`)* |
| Round 5 completion (`rtx4060-laptop`) | `dbbc362` | `82e3542` *(adapted on `rtx4060-laptop`)* |
| P0–P3 Arch prototypes (`rtx4060-arch-exp`) | `4ba8d26` | `74bca03` *(adapted on `rtx4060-arch-exp`)* |
| Restored playable build (`playable-73997f4`) | `73997f4` | `2d7586a` |
| Descriptor-generation fix | `88fa254` | `52e219e` |
| Pre-Round-2 backup (`backup-pre-gemini-round2`) | `64d1294` | `9241f50` |

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and run `cargo xtask policy` before opening a pull request. Never attach or commit proprietary game files, `bcpack-tables*`, or personal paths.

---

## Original Developer Credits & Acknowledgments

**Foxhound Velocity** builds upon the work of the upstream **VIctory** and **foxhound** communities:

- **[readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound)**: Direct upstream fork (`v0.8.2`), RTX/DLSS/Streamline integration, Reflex, launcher, shader/pipeline warmup, and stability/perf work.
- **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)** and its contributors: Original Xbox Series compatibility layer (loader, HLE runtime services, D3D12 backend, and GFX10-to-DXIL shader recompiler).
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)**, **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**, **[codec-d/cool_fox](https://github.com/codec-d/cool_fox)**, **[DexNom/VIctory](https://github.com/DexNom/VIctory)**, **[Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD)**, **[trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)** (Yve, qlfu, Ethan Anderson, Wiktorxd-1, 0xkn0wh3r3, harrisotiropoulos-jpg, mint17, BE29ZZ, ToolxMaster, Miquella135, adrianmjim, Robotniq, Capt-Speed, henriazz10, shawn), **[FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY)**, **[myokex/victory-amd](https://github.com/myokex/victory-amd)** (Spexivus, joroyt, tightfall), Joshua Odom, Geckomacabre, cxy0072019-sketch, Ahyildiz, lichenlang89 (`CuteBooty/victory-8gb`), LucaruluDev, Dastano, Grein, kc01-8, DoubleGhosty, kibagami-nc, Jineggegg, tv7, Dilim0n, Ingenioeren, hatefulpineapple, openragee, edsuuu, MrEjecutor, JokerAttack.
- **[XCL](https://github.com/ivall/xcl)** (`GPL-2.0-only`): Referenced for title behavior; no code copied.
- **NVIDIA Streamline, DLSS, and Reflex**: Owned by NVIDIA and loaded dynamically at runtime from user-supplied binaries.
- **Upstream AI tooling**: Portions of upstream foxhound were written with [Claude Code](https://claude.com/claude-code).
- **Foxhound Velocity Engineering**: Developed collaboratively with **OpenAI Codex** (benchmarking, stability/memory/recovery rollout, DSP overlap fix, descriptor-generation fix, and graphics profile) and **Google Gemini** (Rounds 1–5 + P0–P3 architectural optimizations, PGO pipeline, VAES/AVX2+FMA vectorization, Relaxed Format Casting, Bindless Root SRVs & `ExecuteIndirect` data-merge, Split Preludes, and brand/release engineering).

---

## License & Copyright

- **License**: **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** — see [LICENSE](LICENSE) (Copyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>; original copyright and attribution notices of `VIctory`, `foxhound`, and all contributors are preserved).
- **Asset Policy**: Strictly **no exceptions** — no proprietary game files, shaders, binaries, or `bcpack-tables*` files are shipped in this repository (enforced by `cargo xtask policy` and [docs/asset-policy.md](docs/asset-policy.md)).
- **Warranty Disclaimer**: Provided **AS IS**, without warranty of any kind, as set forth in [LICENSE](LICENSE).
