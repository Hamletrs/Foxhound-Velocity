# Changelog

All notable changes to **Foxhound Velocity** are documented in this file.

## Release Nomenclature

- `Foxhound Velocity v0.1.0 — Experimental Preview`
- `Foxhound Velocity v0.1.1 — Maintenance Update`
- `Foxhound Velocity v0.2.0 — Architectural Update`
- `Foxhound Velocity v0.3.0 — Experimental Update`
- `Foxhound Velocity v1.0.0 — Stable Release` *(only when sufficient stability evidence exists)*

Previous releases, tags, and SHA-256 checksums are preserved so users can roll back if regressions appear.

---

## [Unreleased] — Rebranding & Community Organization
### Added
- **Foxhound Velocity** brand identity (`#0B0F14`, `#00A8FF`, `#2563EB`, `#F8FAFC`, `#94A3B8`) with original geometric fox SVG/PNG assets, banner, social preview (`1280×640`), release graphic template, and multi-size Windows icon (`launcher/Foxhound.ico`).
- Bilingual documentation: redesigned [README.md](README.md) (English) and [README.es.md](README.es.md) (Spanish).
- Community & project files: [ROADMAP.md](ROADMAP.md), [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), GitHub Issue templates, and Release Notes template.
- Launcher visual refresh (`Foxhound.exe`): dark electric-blue theme, custom icon, visible version/experimental badge, direct **Releases** and **Report bug** buttons.

---

## [v0.1.0 — Experimental Preview] (`rtx4060-v0.1.0-preview`)
### Added
- Portable `x86-64-v3` + PGO + Fat LTO (`lto = "fat"`, `codegen-units = 1`) Windows x64 build (`foxhound-windows-x64.zip` + `.sha256`).
- `RTX 4060 Laptop Optimized` tuning profile in both `Foxhound.exe` (*Tuning profile* selector) and `scripts/play-foxhound.ps1`.
- External runtime loading of BCPack constant tables via `VICTORY_BCPACK_TABLES` (purging `bcpack-tables.bin` from repository history).
- GitHub Actions CI workflow (`.github/workflows/ci.yml`) checking `cargo xtask policy`, `cargo check`, and game-free unit tests.
- Anti-leak checks in `xtask/src/policy.rs` blocking `bcpack-tables*`, personal user paths, and credential prefixes.

### Changed & Fixed
- Preserved `VICTORY_BCPACK_TABLES` in `scripts/play-foxhound.ps1` and `launcher/Launcher.cs` (`NotOfShaders` + `Environment_`).
- Bound deferred texture publication to the uploaded descriptor generation (`52e219e`).
- Safe handling of overlapping DSP audio buffers (`2d7586a`) and AVX2+FMA convolution FFT vectorization.
- Fixed UAV access bitmask ordering in enhanced barrier filtering (`b65d8f2`).
- Included Rounds 1–5 + P0–P3 architectural optimizations (`VICTORY_BINDLESS_ROOT_SRVS`, `VICTORY_INDIRECT_DATA_MERGE`, `VICTORY_SMART_BARRIERS`, `VICTORY_SPLIT_PRELUDE`, `VICTORY_GUARD_FIRST`, VAES+AVX2 texture digest, `AskCache`, `BoundRootCache`).
- Inherited upstream `readmet3xt-lab/foxhound` `v0.8.2` and `Marvisak/VIctory` foundations under `GPL-3.0-or-later`.
