# Foxhound Optimization Progress (RTX 4060 Laptop / i7-13620H)

Documento técnico persistente para continuar la optimización personalizada de Foxhound (`v0.8.2` base) sin repetir investigaciones ya realizadas.

> **Nota sobre hashes de commits (histórico local vs. repositorio público):**  
> Este documento conserva en su texto los hashes abreviados del repositorio privado original de desarrollo (`7281175`..`64d1294`). Al preparar el repositorio público [`Foxhound-Velocity`](https://github.com/Hamletrs/Foxhound-Velocity) (antes `Foxhound-RTX4060-Optimized`) se purgó `bcpack-tables.bin` y se anonimizaron rutas locales en todo el historial, generando los hashes públicos equivalentes:
>
> | Hito | Hash histórico local | Hash público equivalente |
> |---|---|---|
> | Base upstream `v0.8.2` (`main`) | `7281175` | `36d9858` *(y adaptada para `VICTORY_BCPACK_TABLES` en `main`)* |
> | Cierre Ronda 5 (`rtx4060-laptop`) | `dbbc362` | `82e3542` |
> | Cierre prototipos P0–P3 (`rtx4060-arch-exp`) | `4ba8d26` | `74bca03` |
> | Compilación jugable restaurada (`playable-73997f4`) | `73997f4` | `2d7586a` |
> | Fix generación de descriptores (`88fa254`) | `88fa254` | `52e219e` |
> | Cierre desarrollo pre-Ronda 2 (`backup-pre-gemini-round2`) | `64d1294` | `9241f50` |

## 1. Hardware y Entorno Objetivo

- **CPU**: Intel Core i7-13620H (Raptor Lake, 6 P-cores / 12 hilos + 4 E-cores / 4 hilos = 16 hilos lógicos; AVX2, FMA, BMI2, SSE4.2, ADX, SHA, VAES, VPCLMULQDQ, GFNI, AVX-VNNI).
- **GPU**: NVIDIA GeForce RTX 4060 Laptop GPU (Ada Lovelace, 24 SMs / 3,072 CUDA cores, 8,188 MiB GDDR6 VRAM, 256 GB/s, límite actual 106.28 W / máx. 120 W, driver 610.88 / 32.0.16.1088, Wave32 nativo).
- **RAM**: 32 GB DDR4 (31.63 GiB visibles, `limited_host_ram() == true`).
- **Discos**:
  - Estado inicial (2026-11-30 17:57): `C:` **0.79 GB libres** (crítico por caché de 4.40 GB en `%LOCALAPPDATA%\victory\cache`).
  - Estado actual (2026-11-30 21:28): `C:` **5.47 GB libres** (`445.85 GB` usados), `D:` **54.08 GB libres** (`877.41 GB` usados).
- **Caché de shaders y pipelines**: Migrada y verificada bit a bit a `D:\FoxhoundCache` (56,554 archivos / 4.40 GB + 83,844 pipelines precalentados, 25,765 shaders verificados; `hits=4227 misses=0` en partida). Configurada vía `<REPO_ROOT>\victory.toml` (git-ignored) y `VICTORY_CACHE_DIR`.
- **Toolchain**: `rustc 1.98.1` / `cargo 1.98.1` (`x86_64-pc-windows-msvc`), `llvm-tools` (`llvm-profdata.exe`), VS 2022 Build Tools, .NET Framework `csc.exe` para `Foxhound.exe`.
- **Streamline / DLSS SDK**: `%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64` (`streamline=2.14.16`, `ngx=310.9.16`).
- **Ejecutable de pruebas**: `<YOUR_GAME_DIR>\game_scarlett_master.exe` (sin modificar).

## 2. Estado Recuperado de OpenAI Codex y Referencias Base

- **Rama actual**: `rtx4060-laptop` sobre `v0.8.2` (`7281175`).
- **Commits de Codex** (`7d9c6df`, `6b3bd3a`, `2c4a8cb`): solo scripts de benchmark (`docs/rtx4060-benchmark.md`, `scripts/play-foxhound.ps1`, `scripts/summarize-run.ps1`), sin cambios al motor Rust.
- **Referencias base de Codex** (`build=dist`, `console=series-x`, `res=1440`, `DLSS Balanced`, `FG OFF`, objetivo 60 FPS):
  - `imagen-dlss`: **6.53 FPS** (90.01 s, 588 frames, media **153.1 ms**, longest **675.8 ms**, 452/588 = 76.9 % >100 ms; `pipelineWarmup: active`, submitting 108.2 ms con 29.5 ms GPU stall por `BEHIND_PLACED`, reserva fantasma de VRAM 1,636 MB).
  - `repeticion-02`: **6.34 FPS** (media 157.7 ms) → **CRASH `LLVM ERROR: out of memory`**.
  - `workers4-03` (`VICTORY_PIPELINE_WORKERS=4`): ~7–8 FPS (mediana 130–152 ms), RAM libre cayó a 462 MiB y commit libre a **60 MiB**, stall `BEHIND_PLACED` de 60.8 ms/frame.

## 3. Mediciones Cuantitativas en Escena 3D Real (Todas con FG OFF, Objetivo 60 FPS)

Todas las corridas autónomas se ejecutaron sobre la misma escena 3D cargada automáticamente desde el guardado del título, 25 s de calentamiento + 60 s de medición continua con `summarize-run.ps1` y muestreo cada 5 s de RAM, commit y `nvidia-smi`.

### Serie X — 1440p — DLSS Balanced (`1484x835 → 2560x1440`), FG OFF (Condiciones exactas de Codex)

| Corrida | Compilación / Configuración | FPS nativos | Media ms | Longest ms | >100 ms | GPU Util / W / VRAM | Commit mín. | Notas clave |
|---|---|---:|---:|---:|---:|---|---:|---|
| Codex `imagen-dlss` | Stock v0.8.2 (`x86-64-v3`, caché en `C:`) | **6.53** | 153.10 | 675.8 | 76.9 % | ~99 % / N/A / N/A | N/A | Warmup activo, 1,636 MB reserva fantasma, stall `BEHIND_PLACED` 29.5 ms |
| `ab-no-new-switches` | Ronda 1 `dist`, switches nuevos OFF (`PLACED*=0`, `REFLEX=off`, `TARGETS_MB=3072`), caché precalentada en `D:` | **11.41** | 87.68 | 160.6 | 29.4 % | 96.0 % / 44.9 W / 6,220 MiB | 530 MiB | Base justa sin warmup: 1,661 MB VRAM bloqueados (`no room`, 57k rechazos) |
| `opt-r1-02` | Ronda 1 `dist` (switches ON: E-cores, VRAM dinámica, `WriterIndex`, batch CBV, Reflex Boost, `PLACED*=1`, native) | **11.95** | 83.70 | 147.6 | 8.0 % | 98.6 % / 48.7 W / 7,255 MiB | 542 MiB | 0 MB reserva fantasma (`room`), `Slots::write` 7.8 → 1.0 ms; aún 0.83/f rechazos `PLACED_READER` |
| `ab-cardbuf-2048` | Ronda 1 + `CARD_BUFFERS_MB=2048` | **12.10** | 82.67 | 157.9 | 7.3 % | 99.8 % / 46.2 W / 6,967 MiB | 590 MiB | Mediana 78.9 ms; buffers de título no eran el principal tráfico PCIe |
| `ab-cardwin-1024` | Ronda 1 + `CARD_WINDOWS_MB=1024` + `CARD_BUFFERS_MB=1600` | **12.61** | 79.28 | 151.8 | **2.8 %** | 98.0 % / 48.6 W / 7,783 MiB | 810 MiB | Demostró bug de umbral 8 GiB en `default_window_card_mb` (presupuesto WDDM ~7.0 GiB < 8 GiB) |
| `ab-barwin-1536` | Ronda 1 + `WINDOWS_BAR_MB=1536` (`CARD_WINDOWS_MB=0`) | **12.04** | 83.08 | 145.1 | 9.7 % | 94.4 % / 46.4 W / 7,805 MiB | 610 MiB | **Descartada**: escrituras CPU write-combined más lentas que 2 lados (`12.04` vs `12.61`) |
| `ab-all-vram-geom` | Ronda 1 + `TEXTURE_BUDGET_MB=1800` + `CARD_WINDOWS_MB=2800` | **12.13** | 82.41 | 152.2 | 6.8 % | 95.9 % / 47.9 W / 7,431 MiB | 1,375 MiB | **Descartada**: recortar presupuesto de texturas aumentó `lists' steps` a 30.6 ms |
| `ab-cpu-tuning` | Ronda 1 + `cardwin-1024` + `PASSES_HOT=0` + `FAST_CORES=1` + `WIDE_THREADS=4` + `DSTORAGE=8` | **11.39** | 87.77 | 137.7 | 24.0 % | 98.6 % / 47.2 W / 7,776 MiB | 503 MiB | **Descartada**: -1.22 FPS (-9.7 %); los defaults de `PASSES_HOT=1`/`FAST_CORES=2` son mejores en i7-13620H |
| `opt-r2-01` | Ronda 2 `dist` (por defecto: fix `placed_read_on_cpu`/`blocked_by`, ventanas 8 GB WDDM, sin `copy_spans` duplicado, barrera indirecta) | **12.74** | 78.48 | 182.3 | 19.4 % | 98.0 % / 50.9 W / 7,833 MiB | 281 MiB | **0.00 rechazos `PLACED_READER`**, `waiting for flights` **30–43 ms → 0.0–0.2 ms**; mediana final 66.2 ms |
| `opt-r2-02` | Ronda 2 `dist` (repetición 2) | **13.04** | 76.66 | 231.5 | 15.9 % | 97.5 % / 53.2 W / 7,769 MiB | 418 MiB | 2.00x Codex; última ventana **15 frames, mediana 67.0 ms, 0 >100 ms**, pico GPU 70.9 W |
| `opt-r3-01` | Ronda 3 `dist` sin PGO (`ask_first` prefetch de `card_steps`, `Step::Refresh` omitido en `does_and_fills`, `ask_more` O(log H), chunks 64 en `flush_all`) | **12.87** | 77.72 | 220.0 | 16.8 % | 98.2 % / 49.9 W / 7,635 MiB | 394 MiB | **`ask_more` 6.9 → 0.0/frame**, hilo de envío **51.1–65.8 ms**, GPU **91–94 %** ocupada por reloj de cola |
| **`opt-r3-pgo-01`** | **Ronda 3 `dist` + PGO** (perfil real de 66.6 mil millones de ejecuciones, fat LTO + Raptor Lake native) | **13.33** | **74.99** | 280.0 | 18.0 % | 87.9 % / 49.2 W / 7,665 MiB | 282 MiB | **Récord Series X (+104.2 % vs Codex)**: hilo envío **50.6 ms**, `card_steps` planning **5.8 ms** (-24 %), sender **9.9 ms** (-26 %), mediana final **66.4 ms** |
| **`opt-r3-pgo-02`** | **Ronda 3 `dist` + PGO** (repetición 2) | **13.05** | **76.60** | 206.1 | 17.9 % | 96.4 % / 50.6 W / 7,858 MiB | 370 MiB | **Promedio PGO 2 corridas: 13.19 FPS (75.80 ms)**, **+102.0 %** vs Codex (`6.53 FPS`) y **+15.6 %** vs `ab-no-new-switches` (`11.41 FPS`) |

### Serie S — DLSS Balanced, FG OFF (Comparativa de techo CPU/VRAM en 8 GB GDDR6)

| Corrida | Compilación / Configuración | FPS nativos | Media ms | Longest ms | >100 ms | GPU Util / W / VRAM | Commit mín. | Notas clave |
|---|---|---:|---:|---:|---:|---|---:|---|
| `ab-seriess-bal` | Ronda 1 `dist` + `cardwin-1024` + `cardbuf-1600` | **13.46** | 74.30 | 158.4 | 2.3 % | 92.1 % / 42.3 W / 7,092 MiB | 4,401 MiB | Submitting CPU 51.2 ms, `room` en VRAM |
| **`opt-r3-pgo-seriess`** | **Ronda 3 `dist` + PGO** (defaults integrados) | **15.27** | **65.51** | 152.2 | 9.4 % | 94.7 % / 45.0 W / 6,994 MiB | **4,250 MiB** | **+1.81 FPS (+13.4 %) sobre Ronda 1**; última ventana **17 frames, mediana 60.3 ms**, `VICTORY_THIN` **215.8 ms**, VRAM `room` (`6,285/7,001 MB`), **2.6–3.1 GB RAM libre** |

### Perfilado GPU (`diag` con `VICTORY_GPU_TIMING=1` y pruebas de barreras)
- `diag-gpu-profile-01`: Tiempo GPU puro por frame en Series X 1440p DLSS Balanced = **56.7 ms** en 1,170 tipos de comandos (`indirect` **32.1 ms** en 4,197 comandos, `dispatch` **15.3 ms** en 1,349, `mesh` **5.0 ms** en 734, `alias copy` **2.4 ms** en 82, `draw` **1.6 ms** en 234, `copy` 0.2 ms) + ~12–16 ms de sobrecarga D3D12/VRAM/PCIe = techo físico GPU de **~66–73 ms (~13.5–15 FPS)** en los 24 SMs / 256 GB/s de la RTX 4060 Laptop.
- `diag-bar-groups` (`VICTORY_BARRIER_TEST=groups`): **11.75 FPS** (`diag`), GPU activa ~71.5 ms → eliminar los 851 `barrier_groups` no aportó ganancia medible en Ada Lovelace (**descartado**).

## 4. Commits Registrados en `rtx4060-laptop` (Todos Reversibles y Probados)

1. `1f6406c` — `Keep background pipeline compilers on E-cores and guard against commit OOM` (`cores.rs`, `pipeline/make.rs`)
2. `e592c8a` — `Scale render-target VRAM reserve with DLSS mode on 8 GB GPUs` (`resource.rs`)
3. `a6b7c88` — `Index card_steps writers in O(log W) and batch Slots::write CBV updates` (`host/card_steps.rs`, `descriptor.rs`, `descriptor/host.rs`)
4. `3ae4d3b` — `Enable standalone NVIDIA Reflex Boost, placed card steps, and Raptor Lake native dist build` (`streamline/abi.rs`, `streamline.rs`, `scripts/play-foxhound.ps1`, `scripts/build-launcher.ps1`, `launcher/Launcher.cs`)
5. `caaf358` — `Document RTX 4060 Laptop optimization baselines, changes, and verification` (`OPTIMIZATION_PROGRESS.md`)
6. `732ff42` — `perf(gpu): fix placed copy ordering checks and drop duplicate copy_spans walk` (`host/card_steps.rs`, `host/place.rs`, `host.rs`)
   - Corrigió `placed_read_on_cpu` para inspeccionar solo pasos posteriores (`does[p + 1..]`) y `blocked_by` para rastrear `placed` en orden de ejecución (redujo rechazos `PLACED_READER` de `0.58–0.92/frame` a **`0.00`** y `waiting for flights` de **30–43 ms → 0.0–0.2 ms/frame**).
   - Añadió `Batch::extend_copy_spans` para evitar re-recorrer ~210 listas en `Host::submit` cuando `asked_first` ya las calculó.
7. `c032e53` — `perf(gpu): enable card window residency by default on 8 GB WDDM budgets` (`shadow.rs`)
   - Ajustó `default_window_card_mb` al umbral WDDM de GPUs de 8 GB (`>= 6.5 GiB` → 15 %, máx. 1,024 MiB) y `default_card_limits_mb` (`<= 12 GiB`: 22 % → 1,581 MiB en presupuesto de 7,188 MiB), moviendo **~1.93 GB** de buffers y ventanas a GDDR6 por defecto sin requerir variables de entorno.
8. `abf1fdb` — `perf(gpu): drop redundant trailing global UAV barrier in indirect clamp` (`indirect.rs`)
   - Eliminó la barrera global UAV redundante al final de `clamp()` (igualando `indirect/batch.rs:295`).
9. `5533088` — `perf(gpu): prefetch card_steps ranges in ask_first, narrow ask_more, and coarsen flush_all chunks` (`host.rs`, `watch.rs`)
   - Incluyó rangos de `Step::Fill`/`Step::Copy`/`Step::Placed` tocados por `written` en `ask_first` (`copy_spans_with_card_reads`), eliminando el 100 % de los fallbacks síncronos `ask_more` (`6.9 → 0.0/frame`).
   - Búsqueda binaria `O(log H)` en `watch::ask_more` y chunks de 64 elementos en `Batch::flush_all`.
10. `73d8e72` — `perf(gpu): omit Step::Refresh from card_steps planning arrays on fill-only fast path` (`host/card_steps.rs`)
    - Omitió ~9,000 `Step::Refresh`/frame de `does_and_fills` (verificación diferida `elsewhere_in_runs` solo cuando se toma un `Does::Copy`).
11. `a4d5b0f` — `build: add opt-in pgo-gen flush feature and -PgoProfile support in build-launcher.ps1` (`apps/victory/Cargo.toml`, `crates/victory-hle/Cargo.toml`, `crates/victory-hle/src/modules/lifecycle.rs`, `scripts/build-launcher.ps1`)
    - Feature opt-in `pgo-gen` que invoca `__llvm_profile_write_file()` antes de `TerminateProcess` para capturar `.profraw` completos del juego real, y parámetro `-PgoProfile` en `build-launcher.ps1`.
12. `9279e8b` — `docs: update OPTIMIZATION_PROGRESS.md with Round 1-3 and PGO benchmark results`
13. `826fc64` — `perf(round4): VAES texture digest, O(written) plan_stale, merged flush, AVX2+FMA DSP` (`texture.rs`, `shadow.rs`, `watch.rs`, `host.rs`, `draw.rs`, `dsp/convolve.rs`)
    - **`texture::digest` con VAES + AVX2** (`_mm256_aesenc_epi128`, 4 carriles de 256 bits = 128 B/iteración en Raptor Lake + finalizador encadenado de 2 rondas `MixColumns²` por carril): redujo conteos PGO de `texture::digest` en **-80.5 %** (`2.55B → 497M`) y bajó `texture refreshes` de **20–28 ms → 11.8–15.2 ms/frame**.
    - **`Copied::unseen` + ruta rápida `O(written)` en `Shadow::plan_stale` y `stale_pages_in` + `O(1)` en `watch::nothing_new_in`**: evita recorrer las 2,784 páginas del heap de 174 MiB en cada refresh cuando `ranged != 0 || unseen == 0`.
    - **Fusión de `refresh_textures` en la fase `first` de `Batch::flush_all` (`wide_chunks`)**: elimina una barrera de wakeup/join del pool de hilos por cada flush (~38/frame).
    - **Eliminación de 6,299 `LOCK XCHG`/frame en `State::early_textures`** (`FRAME.load(Relaxed) != frame && FRAME.swap(...) != frame`).
    - **Vectorización AVX2 + FMA en `dsp/convolve.rs`** (tablas de twiddles contiguas por etapa + butterflies AVX2/FMA en FFT de 2048 pts + MAC complejo desenrollado 2× en `accumulate_spectrum_avx2`): eliminó `XDspSubmitCommand` (#2, 1.54B) y `Fft::run` (#11, 383M) por completo del Top 15 del nuevo perfil PGO.
14. `0f91055` — `perf(round5): 92% VRAM window cutoff, write-watch split/refusal cache, epoch mapped cache, D3D12 root dedup` (`shadow.rs`, `watch.rs`, `host/card_steps.rs`, `draw.rs`)
    - **`window_card_percent()` (`VICTORY_CARD_WINDOWS_PERCENT`, default `92 %` con `card_room_kept_on()`)**: sustituyó el corte fijo de `80 %` en `window_room_for`.
    - **`MAPPING_EPOCH` + `AskCache` en `watch.rs`**: caché de fronteras de reservación (`splits`) y rangos rechazados (`refused`) en `ask_ahead`/`ask_run`/`ask_rest` + deduplicación de `alone`, invalidados automáticamente en cualquier alloc/free/unmap/remap/split. Redujo `asking the write watch` de **11.0–12.2 ms → 9.0–9.7 ms/frame**.
    - **Caché thread-local de páginas mapeadas en `card_steps::mapped()`** indexado por `watch::mapping_epoch()` (evita cientos de `ReadProcessMemory` redundantes por envío).
    - **`BoundRootCache` en `draw.rs` (`State`)**: deduplicación por slot de `Set*Root32BitConstants` (hasta 2 parámetros simultáneos para VS/MS + PS), `Set*RootCBV/SRV/UAV` y `Set*RootDescriptorTable`, invalidado al cambiar `host_roots[domain]` o heaps. Redujo `State::bind` de `2.36B → 313M` conteos PGO.

## 5. Resultados Cuantitativos — Rondas 4, 5 y Matriz Final de 4 Perfiles (PGO Reentrenado, FG OFF)

> Todas las pruebas se ejecutaron con **Frame Generation DESACTIVADO**, `VICTORY_FRAME_INTERVAL_MS=16.667`, `VICTORY_REFLEX=boost`, caché en `D:\FoxhoundCache`, `throttleMasks=0x0`, `smClockMHz=2565`, `memClockMHz=8101`, `enforcedPowerW=90 W`.

| Corrida | Perfil (FG OFF) | FPS | Mean ms | Median / p95 ms | 1% low / 0.1% low FPS | >100 ms | GPU Util / Mem Util / Power / Temp | GPU Activa / Card Idle | Submitting CPU | Texture Refreshes | Free Commit mín. |
|---|---|---:|---:|---|---|---:|---|---|---:|---:|---:|
| Codex `imagen-dlss` | Stock v0.8.2, Series X 1440p DLSS Bal | **6.53** | 153.10 | ~130 / N/A | N/A / 1.48 | — | ~99% / N/A / N/A | N/A | 108.2 ms | N/A | ~60 MiB |
| `mat-ss-perf` (R3 PGO) | R3 PGO, **Series S DLSS Perf** (`640×360`) | 14.22 | 70.30 | 69.0 / 106.3 | 7.46 / 6.06 | 98 | 88.2% / 10.1% / 42.2 W / 65.7°C | 50.8 ms / 19.5 ms | 75.1 ms | 20.1–28.3 ms | 3,751 MiB |
| `r4-ss-perf` (R4) | R4, **Series S DLSS Perf** | 14.58 | 68.60 | 67.5 / 104.1 | 7.96 / 7.17 | 98 | 88.3% / 10.6% / 43.2 W / 64.6°C | 58.1 ms / 10.5 ms | 64.9 ms | 15.2 ms | 3,519 MiB |
| **`r5-ss-perf` (R5+PGO)** | **R5 + Fresh PGO, Series S DLSS Perf** | **15.42** | **64.86** | **64.9 / 92.0** | **8.38** / 5.84 | **34** | **96.5%** / 10.5% / 43.2 W / 63.1°C | **58.0 ms / 6.9 ms** | **57.8 ms** | **14.2 ms** | **3,704 MiB** |
| `mat-ss-bal` (R3 PGO) | R3 PGO, **Series S DLSS Bal** (`742×418`) | 13.74 | 72.79 | 72.1 / 106.1 | 6.90 / 5.87 | — | 91.6% / 10.6% / 44.3 W / 65.4°C | 64.8 ms / 8.0 ms | 61.9 ms | 20–28 ms | 3,619 MiB |
| `r4-ss-bal` (R4) | R4, **Series S DLSS Bal** | 14.24 | 70.23 | 69.5 / 106.3 | 7.65 / 7.08 | — | 95.4% / 11.9% / 47.5 W / 65°C | 54.3 ms / 15.9 ms | 63.4 ms | 13.5 ms | 3,494 MiB |
| **`r5-ss-bal` (R5+PGO)** | **R5 + Fresh PGO, Series S DLSS Bal** | **14.79** | **67.60** | **68.1 / 93.9** | **8.26 / 7.55** | **33** | **97.3%** / 10.8% / 43.7 W / 64°C | **54.9 ms / 12.7 ms** | **56.8 ms** | **11.8 ms** | **3,789 MiB** |
| `mat-sx-perf` (R3 PGO) | R3 PGO, **Series X 1440p DLSS Perf** | 12.83 | 77.92 | 75.3 / 110.6 | 6.17 / 3.16 | — | 90.6% / 12.1% / 49.5 W / 68.3°C | 70.3 ms / 7.6 ms | 63.4 ms | ~22 ms | 560 MiB |
| **`r5-sx-perf` (R5+PGO)** | **R5 + Fresh PGO, Series X 1440p DLSS Perf** | **13.19** | **75.79** | **75.2 / 103.6** | **6.57 / 4.97** | 96 | **98.3%** / 13.4% / 48.4 W / 66°C | **63.3 ms / 12.5 ms** | 71.4 ms | 20.1 ms | 394 MiB |
| `opt-r3-pgo` (R3 PGO) | R3 PGO, **Series X 1440p DLSS Bal** | 13.19 | 75.80 | ~70 / N/A | N/A | — | 88–96% / ~12% / 50 W / 68.5°C | ~70 ms / ~5 ms | 50.6 ms | ~22 ms | 282–370 MiB |
| **`r5-sx-bal` (R5+PGO)** | **R5 + Fresh PGO, Series X 1440p DLSS Bal** | **12.91** | **77.45** | **75.8 / 105.0** | **6.55 / 5.81** | 76 | **95.1%** / 13.4% / 49.2 W / 66.1°C | **71.6 ms / 5.9 ms** | **57.4 ms** | **15.2 ms** | 429 MiB |

### Mejoras clave conseguidas en Rondas 4 + 5 + PGO fresco (vs Ronda 3 PGO y Stock v0.8.2)
- **Series S + DLSS Performance**: **14.22 → 15.42 FPS (+8.4 % vs R3, +136 % vs stock)**; frametime `p95` bajó **-14.3 ms** (`106.3 → 92.0 ms`), frames `>100 ms` cayeron **-65 %** (`98 → 34`), `1% low` subió **+12.3 %** (`7.46 → 8.38 FPS`), el hilo de envío bajó **-17.3 ms (-23 %)** (`75.1 → 57.8 ms`) y el tiempo ocioso de GPU bajó de **19.5 ms → 6.9 ms**.
- **Series S + DLSS Balanced**: **13.74 → 14.79 FPS (+7.6 % vs R3, +126 % vs stock)**; `1% low` **+19.7 %** (`6.90 → 8.26 FPS`), `0.1% low` **+28.6 %** (`5.87 → 7.55 FPS`), `texture refreshes` **-45 %** (`20–28 → 11.8 ms`).
- **Series X + 1440p DLSS Performance**: **12.83 → 13.19 FPS (+2.8 % vs R3)**, `0.1% low` **+57.3 %** (`3.16 → 4.97 FPS`).
- **Series X + 1440p DLSS Balanced**: **12.91 FPS** (**+97.7 % vs 6.53 FPS stock**), con `vramUsedMiB = 7,929 MiB / 8,188 MiB` (`texture queue: no room`, lo que confirma que en Series X 1440p los 8 GB de VRAM están al límite físico).

## 6. Diagnóstico Cuantitativo del Techo Arquitectónico hacia 30 FPS Nativos (33.33 ms)

Aun reduciendo la resolución interna de renderizado a **640×360** (**Series S + DLSS Performance**, 16× menos píxeles que 1440p), **tanto la CPU como la GPU permanecen ~1.7× por encima del presupuesto de 33.33 ms/frame**:

1. **Límite de GPU activa (`54.9–58.0 ms/frame` en 640×360 — techo físico ~17–18 FPS aunque CPU = 0 ms)**:
   - **Sin throttling**: `throttleMasks = 0x0`, `smClockMHz = 2565 MHz`, `memClockMHz = 8101 MHz`, `63–66 °C`, `43 W / 90 W`.
   - **Utilización del controlador GDDR6 (`memUtilPct`) solo `10.5–10.8 %`** mientras `gpuUtilPct = 96.5–97.3 %`: los warps quedan bloqueados por latencia en:
     - **`4,207–4,698` llamadas `ExecuteIndirect`/frame** (~32 ms GPU) con un promedio de apenas **4.6–5.0 mesh threadgroups por draw** en 24 SMs (no fusionables por `indirect::merge` porque el título cambia bindings de tabla/CBV `2,805–3,172×/frame`).
     - **`~2.5–4.7 GB` de buffers/ventanas en RAM compartida del sistema sobre PCIe Gen4 x8 (~12 GB/s vs 256 GB/s GDDR6)**: la VRAM disponible en WDDM (`~6.85 GB`) no puede alojar simultáneamente 2.3 GB de texturas + 1.0 GB de render targets + 1.0 GB de buffers del título + 2.5–3.5 GB de ventanas de geometría/meshlets.
     - **`~15 ms` en ~1,350 dispatches compute GFX10→DXIL** (emulación Wave64→Wave32 en Ada + `186` clamps indirectos + `60` pases de hash + `399` pases de comparación GPU→CPU + `836` grupos de barreras UAV globales) + `2.4 ms` en `82` `alias copy` (`R32_UINT → R9G9B9E5`).
   - Alrededor del **88 % del tiempo de GPU es independiente de la resolución de píxeles** (geometría, compute, bus PCIe x8 y sobrecarga de emulación).

2. **Límite de CPU en el hilo de envío (`56.8–57.8 ms/frame` — techo ~17.5 FPS aunque GPU = 0 ms)**:
   - `15.9 ms` en refreshes de copias sombra (`~9,000` spans en 34–38 flushes; `11.8–14.2 ms` en refreshes de texturas entre hilos).
   - `9.0–9.7 ms` en syscalls de kernel `GetWriteWatch` (`ntoskrnl`).
   - `6.3–7.3 ms` en `send::take` (empaquetando `26,000–48,000` rangos sucios, `30–38 MB/frame`) + `4.9–7.5 ms` en hilo de envío D3D12.
   - `5.2–6.4 ms` en `card_steps` (planificación y grabación de ~2,800 fills/copias en GPU).
   - `3.7–5.6 ms` en `merge_under_writes` (comparación CPU de páginas escritas bajo vuelos activos).
   - `~9 ms` en `run_deferred`, copias/fills, heaps y sweep.

## 7. Estado de Verificación, Binario Final y Espacio en Disco

- **`cargo xtask policy`**: `292 files ok`.
- **`cargo clippy -p victory-gpu -p victory-hle -- -D warnings`**: **0 warnings, 0 errors**.
- **Tests unitarios**: **`victory-gpu`: 474 passed, 0 failed**; **`victory-hle::modules::dsp`: 4 passed, 0 failed**.
- **Paquete final Round 5 + Fresh PGO + Fat LTO + Raptor Lake native** (`target\foxhound-windows-x64`, commit `0f91055`, 0 advertencias de hash mismatch PGO):
  - `victory.exe`: `13,757,440` bytes, SHA-256 `26F444795C057E372536B3F89A3075B596A8F1BF506F3E614526DB5A12BEB211`
  - `Foxhound.exe`: `95,744` bytes, SHA-256 `152AB70C047204E7D8CBDDE56EA15B1C3C8478C79AD77C80F99C101154BCF8E0`
  - `foxhound-windows-x64.zip`: `5,706,423` bytes, SHA-256 `6120C0775DEB29904DEB2BDD2B41C39AD0F11CC4414BD514A9EED5B6314B5A7E`
  - Perfil PGO fresco en `target\pgo-data\merged.profdata` (`5,219,648` bytes, 14,997 funciones, 47.7 mil millones de conteos).
- **Espacio libre en disco**: `C:` **2.89 GB libres** (`%LOCALAPPDATA%\victory\logs` ocupa 253 MB; conviene vigilar el espacio libre de `C:` o limpiar logs antiguos si se van a hacer sesiones largas), `D:` **52.62 GB libres** (`D:\FoxhoundCache`). No se ha modificado ninguna configuración de Windows.
- **Estabilidad**: **0 crashes OOM** y **0 errores fatales (`ERROR` / `device removed`)** en todas las corridas de Rondas 4 y 5.

## 8. Optimizaciones Descartadas y Motivos

- **`panic = "abort"` en `dist`**: Incompatible con `std::panic::catch_unwind` en `list/thin.rs` y `watch.rs`.
- **`VICTORY_WINDOWS_BAR_MB=1536`** (`ab-barwin-1536`): `12.04 FPS` vs `12.61 FPS` de ventanas de dos lados (`CARD_WINDOWS_MB=1024`) por escrituras CPU más lentas sobre BAR WC.
- **Reducir presupuesto de texturas a 1,800 MB para meter todas las ventanas en VRAM** (`ab-all-vram-geom`): `12.13 FPS` vs `12.61 FPS`; aumentó thrashing de texturas y `lists' steps` a 30.6 ms.
- **`VICTORY_JOIN_PARTS=8`** (`r4-ss-perf-join8`): `14.23 FPS` vs `14.58 FPS` default; no aportó ganancia adicional sobre el default actual.
- **Desactivar `VICTORY_PASSES_HOT=0` / bajar `FAST_CORES=1` / `WIDE_THREADS=4`** (`ab-cpu-tuning`): `11.39 FPS` (-9.7 %).
- **Eliminar `barrier_groups`** (`diag-bar-groups`): Sin ganancia medible en GPU Ada Lovelace (~71.5 ms GPU activa).
- **Volcado PGO con `%c` continuo o UCRT `exit(0)`**: Resuelto limpiamente llamando a `__llvm_profile_write_file()` detrás de `--features pgo-gen`.

## 9. Próximos Pasos Recomendados

1. **Prueba interactiva en partida con control del personaje**: Validar calidad visual, respuesta de entrada con **Reflex Boost** y estabilidad en desplazamiento rápido usando el paquete final en `target\foxhound-windows-x64` (recomendado **Series S + DLSS Balanced/Performance** por sus ~14.8–15.4 FPS nativos, `p95 ~92 ms` y `3.7+ GB` de commit libre).
2. **Evaluar DLSS Frame Generation sobre la base nativa optimizada**: Dado que el techo físico/arquitectónico nativo en RTX 4060 Laptop 8 GB (PCIe x8) + i7-13620H se sitúa alrededor de **~15–17 FPS** por el doble muro CPU (`57 ms`) + GPU (`55 ms`), activar DLSS Frame Generation sobre **~15.4 FPS nativos + Reflex Boost** permite acercarse a **~28–30 FPS fluidos** sin recortar calidad gráfica ni romper coherencia.
3. **Si se desea seguir atacando el techo nativo a largo plazo (cambios arquitectónicos mayores)**:
   - **Coherencia GPU↔CPU sin 399 pases de comparación ni `GetWriteWatch` masivo**: explorar mapeo directo / seguimiento fino por páginas sucias solo en el heap de 174 MiB (`0x317e0000`, responsable de `2.58 GB/frame` en refreshes y `365 MB/frame` en compares).
   - **D3D12 Relaxed Format Casting (`ID3D12Device10`)**: eliminar los `82` `alias copy` (`R32_UINT → R9G9B9E5`, ~2.4 ms GPU).
   - **Multi-Draw Indirect con argumentos raíz / reducción de cambios de binding** en `ExecuteIndirect` (~32 ms GPU) y optimización de `victory-shader` para reducir coste de los compute dispatches GFX10→DXIL (~15 ms GPU).

## 10. Auditoría arquitectónica independiente tras la ronda 5

**Objetivo vigente:** 30 FPS nativos estables o más, con Frame Generation desactivado y conservando la fidelidad del perfil de referencia. La propuesta histórica de FG en la sección 9 queda fuera de este objetivo. Auditoría del árbol limpio `ddc4bc1` sobre `0f91055` y los registros locales ya existentes. Antes de escribir, Windows mostraba **3,38 GiB libres en C:** y **52,62 GiB en D:**. Esta fase usa los registros existentes y añade solo documentación.

### Evidencia revisada y correcciones de interpretación

| Comprobación | Resultado y alcance |
|---|---|
| Historial de Git | `826fc64` optimizó el hash con VAES, la selección de rangos sucios y la agrupación de flushes. `0f91055` añadió el umbral de residencia, cachés del seguimiento y deduplicación de argumentos raíz. También están presentes la agrupación de clamps, la eliminación de la barrera redundante y el traslado de ventanas a VRAM de rondas previas. Las propuestas siguientes cambian la representación del trabajo o de la coherencia. |
| Base de juego | Los resultados de ronda 5 registrados arriba son **15,42 FPS** en Series S Performance y **12,91–13,19 FPS** en Series X. En la ventana final de Series S Performance el log confirma **57,8 ms** de preparación, **6,9 ms** con cola sin trabajo propio y **89 %** ocupado según ese reloj. Los **58 ms** de GPU activa son una estimación de cola, coherente con esa ventana. La utilización de NVML mide otra cosa y se conserva como dato separado. |
| Ejecuciones indirectas | La ventana final de `target/r5-ss-perf-console.log` muestra **4.250**, **0 elegibles para el agrupador existente**, **2.850** rechazadas por cambio de binding general, **10** por constantes raíz y **1.087** por cambio de tipo o pipeline, entre otros motivos. Es el primer motivo que devuelve el agrupador. Quitar un motivo puede descubrir otro. Los **32,1 ms** históricos de la categoría indirecta vienen de Series X con instrumentación que envía cada lista por separado. Incluyen el trabajo ejecutado por el comando. El coste fijo de emisión y el coste de la geometría siguen sin aislarse en la ronda 5. |
| Coherencia y tráfico | En la ventana final S Performance, **8.132 de 9.282** refreshes se sabían vacíos, aunque se visitaron. El hilo de envío registró **15,9 ms** de refreshes y **9,0 ms** en la fase de write watch, incluidos **1,6 ms** para preparar las consultas. Otra ventana registró **31,7 MB** subidos en **51.867 rangos**, **6.523 piezas** comparadas en la GPU y **12,6 MB** recuperados en **329 piezas**. Estos contadores cubren las rutas que instrumentan. Un rango revisado, una copia virtual reservada y los bytes efectivamente transferidos por PCIe son medidas distintas. |
| Host y shaders | El log confirma `WaveLaneCountMin=32`, `Max=32` y soporte general de casting relajado. La traducción ya simplifica SSA/DXIL, reconoce reducciones de onda y tiene variantes exactas y fallbacks. Los **15,3 ms** históricos de `dispatch` agrupan trabajo heterogéneo. Hace falta atribuir tiempo a cada shader y a cada pase de FoxHound antes de asignar una fracción a Wave64. |

El presupuesto de 30 FPS es **33,33 ms por fotograma**. Frente a las referencias de 58,0 ms de cola activa y 57,8 ms de preparación, la magnitud de reducción es **~24–25 ms en cada lado**, antes de reservar margen para esperas, presentación y colas. CPU y GPU se solapan y la cadena crítica cambia entre escenas. La cola activa, el tiempo de cada comando y los tramos de varios hilos no deben sumarse como costes independientes. El p95 de 92,0 ms deja **58,7 ms** de distancia al presupuesto en la cola de la distribución. Los contadores disponibles tampoco establecen un techo físico de Ada ni demuestran que un porcentaje fijo sea independiente de la resolución. La baja utilización de memoria NVML admite varias explicaciones, entre ellas pausas del front end, latencia de accesos, ocupación y dependencias.

### P0. Censo de pasadas y atribución de la ruta crítica

- **Diseño.** Añadir diagnóstico por región ordenada de una lista y por envío, con identificadores correlacionables, tipo de comando, PSO, digests por etapa, versión de bindings, clase del recurso y origen del trabajo (título o FoxHound). Etiquetar las fronteras por barrera, dependencia, consulta y estado. Medir colas con timestamps calibrados, sin serializar cada lista en la corrida que compare FPS. Calcular fuera de línea cuántos grupos quedarían si se virtualizaran solo tablas, también CBV y finalmente argumentos. Recalcular los motivos tras cada simulación y ponderar las familias por GPU y CPU.
- **Separación de costes.** En un replay local, comparar miles de comandos triviales contra registros agrupados con los mismos resultados. Repetir con el trabajo real de una familia manteniendo grupos y recursos. Medir número de llamadas host, número real de registros, SM activos, ocupación y esperas por memoria/barrera. Si se usa Nsight, hacerlo con captura breve y medir su perturbación. Para transferencias medir bytes subidos, leídos de vuelta y estimación del tráfico sobre PCIe por separado. Registrar los bytes examinados por hash, los bytes útiles y el presupuesto DXGI local y no local.
- **Archivos y riesgos.** `draw.rs`, `indirect/merge.rs`, `host.rs`, `host/stamps.rs`, `copystat.rs` y `replay/` en `victory-gpu`. IDs y agregaciones acotados para evitar contaminar el envío y llenar C:. Los perfiles de reproducción se guardarán fuera del repositorio en D: si el espacio lo permite. [Relojes y motivos de espera en NVIDIA Nsight Graphics](https://docs.nvidia.com/nsight-graphics/UserGuide/gpu-trace-ui.html)

### P1. Convertir el binding variable en datos y agrupar trabajo mesh

- **Hipótesis.** La deduplicación de la ronda 5 ahorra llamadas para un estado idéntico. La oportunidad nueva es representar un estado distinto por registro. Para una familia con el mismo PSO, root signature, heaps, RTV/DSV, estado dinámico y orden, traducir el acceso de sus etapas a una tabla de parámetros por registro. Una firma host con una constante raíz de índice seguida de `DISPATCH_MESH` puede recorrer registros contiguos. Capturar valores, índices y versiones en su punto de visibilidad original. Mantener vivos los descriptores y los recursos hasta su fence, con bounds checks y el tratamiento actual de nulos. Empezar con el layout más simple y conservar ruta original para estados incompatibles. Si requiere indexación directa del heap, comprobar SM 6.6 y binding tier 3. Una firma indirecta no cambia tablas ni PSO, y los slots modificados por ella deben invalidarse tras ejecutar.
- **Segunda etapa condicionada.** Si baja la emisión y la GPU sigue limitada por miles de despachos pequeños, compilar una variante de mesh que reciba un índice de trabajo y use rangos acumulados o una tabla explícita grupo→registro. Un despacho por cohorte asignaría grupos de varios registros, reconstruyendo el identificador lógico del grupo y leyendo sus bindings. Preparar argumentos, conteos acotados y tabla en GPU cuando produzca los argumentos la GPU. No añadir una lectura de vuelta para construirlos. Empezar en un pase opaco probado sin efectos laterales dependientes de orden. Cortar grupos ante barreras, consultas, copias, cambios de PSO y dependencias RAW/WAR/WAW. Probar geometría de profundidad igual, blending, predicación y conservación de límites, conteos y presupuesto del clamp antes de ampliar cobertura.
- **Impacto potencial y decisión.** Los ~32 ms históricos son el coste de toda la categoría en otro perfil, y sirven para priorizar, no como ahorro. Las 2.850 fronteras dominadas por binding indican dónde medir elegibilidad. Si la secuencia se fragmenta en tramos mínimos al recomputar todos los motivos, descartar la ampliación general y buscar la familia dominante. Medir por separado caída de llamadas, grupos útiles, coste de tabla/indexación, coste de replay GPU y tiempo de grabación/envío. Exigir igualdad de conteos y salidas, ausencia de problemas en oclusión/sombras y beneficio en las dos mediciones pertinentes antes de combinar cambios.
- **Archivos.** `victory-gpu/src/{draw,root,descriptor,signature,host}.rs`, `descriptor/host.rs`, `indirect/{merge,batch}.rs`, `pipeline/host.rs`, `replay/` y `victory-shader/src/{resource,io,emit/lower}.rs`. Versionar cachés de traducción y PSO. Work Graphs queda como ensayo posterior para una familia con capacidad confirmada y ventaja frente al prototipo. [Firmas indirectas de D3D12](https://microsoft.github.io/DirectX-Specs/d3d/IndirectDrawing.html) · [Mesh shaders](https://microsoft.github.io/DirectX-Specs/d3d/MeshShader.html) · [Recursos dinámicos en SM 6.6](https://microsoft.github.io/DirectX-Specs/d3d/HLSL_SM_6_6_DynamicResources.html)

### P1. Coherencia por región y generación, en ambos sentidos

- **CPU→GPU.** En una única familia de buffers identificada por vida de la asignación, alias físico y uso observado, indexar lectores por página y registrar páginas modificadas en un diario por época. Alimentarlo con los caminos ya conocidos de guardas, vistas y escrituras del runtime. Consultar `GetWriteWatch` por reserva y ventana de consumo para la memoria que lo requiera; conservar los cambios para *todos* sus consumidores hasta avanzar cada copia a la época correspondiente. La generación de mapeo de R5 ayuda a invalidar la identidad del rango; añadir una versión distinta para el contenido. Unir solo dependencias demostradas y generar trabajo desde las páginas cambiadas intersectadas con el índice de lectores. Conservar snapshots inmutables por envío donde el título o la capa puedan adelantar una escritura. Ante alias o escritores desconocidos se usa la ruta actual. Consultar con reset en una operación cuando proceda y conservar las escrituras concurrentes. [Semántica de GetWriteWatch](https://learn.microsoft.com/en-us/windows/win32/api/memoryapi/nf-memoryapi-getwritewatch)
- **GPU→CPU.** Clasificar primero consumidores CPU por *uso real* y clase de evidencia. Elegir una familia donde se puedan identificar todos los escritores y el punto en que el título recibe el fence. Registrar en el productor los bloques potencialmente escritos, mediante anotación estática o bitmaps de UAV escritos por shaders traducidos, con acumulación por grupo cuando resulte legal y rentable. Compactar candidatos en GPU antes de comparar o retornar. El primer prototipo conserva la comparación semántica, la fusión por dword y la señalización original: una marca de escritura no distingue un valor que cambió de una escritura del mismo valor. Mantener la ruta actual para alias desconocidos, escrituras de copia/clear/atomics no cubiertas, UAV nativos, lecturas directas del título y bits sin cobertura. Solo considerar residencia exclusivamente GPU si la ausencia de consumidores CPU queda probada para esa clase.
- **RAM↔VRAM.** Sobre esas mismas generaciones, medir reutilización y latencia por región antes de decidir residencia. Probar un conjunto acotado de regiones de geometría de solo lectura, identificado por la clave de uso y no por una dirección de un log. Subirlo una vez por versión y reutilizarlo localmente hasta invalidación, con deduplicación de copias entre consumidores solo cuando compartan contenido, rango y visibilidad. Ponderar bytes locales por reutilización, dependencia crítica y coste de reenvío. El presupuesto WDDM dinámico sigue siendo el límite, con retirada tras fences y prioridad de texturas/RT necesarios. Limitar la cola de staging y publicar por fence. Un canal de copia separado solo merece prototipo si la traza prueba solapamiento real y menor tiempo extremo a extremo, con el orden de visibilidad intacto.
- **Impacto potencial y decisión.** Objetivo del prototipo CPU: evitar recorrer la mayoría de refreshes vacíos de la familia elegida y bajar el tiempo de consultas/planificación, sin pasar ese coste a fallos de página. Objetivo GPU: reducir bytes comparados, readbacks y esperas cuando el productor modifica una parte pequeña. Si prácticamente todo está sucio o el marcado compite con el shader original, reducir el alcance. Los 15,9 y 9,0 ms de referencia caracterizan fases que se deben volver a medir en conjunto. No se presupone que sean eliminables ni que el heap histórico de 174 MiB sea el mismo en cada sesión.
- **Archivos y pruebas.** `victory-gpu/src/{watch,shadow,host,land,titlewrite,inplace}.rs`, `host/{send,spans,traffic,card_steps}.rs`, `copystat.rs`, `resource.rs` y `victory-shader/src/{resource,emit/lower}.rs` para cobertura de efectos. Probar escritura concurrente CPU/GPU en el mismo bloque y dword, escrituras del mismo valor, escrituras por alias y por kernel, liberación y remapeo en la misma dirección, invalidación y reuse con envíos en vuelo. Probar lectura de resultados al despertar el título, incluyendo física del agua. Añadir comparación de bytes contra la ruta de referencia durante el piloto para detectar cambios perdidos. Mantener privilegios y protecciones existentes.

### P2. Especialización de GFX10→DXIL por semántica de onda

- **Hipótesis.** El mayor candidato del traductor es reducir intercambios y sincronización en shaders calientes, preservando la semántica lógica de 64 lanes. P0 debe clasificar por digest y variante elegida, con grupos lanzados, DXIL validado, LDS, barreras y tiempos/esperas. Separar los kernels del título de clamps, hashes y comparaciones de la capa. Elegir uno o dos digests por tiempo acumulado.
- **Diseño.** Representar dependencias entre mitades en la IR de onda como primitivas con alcance y convergencia explícitos. Si cada resultado relevante depende solo de su mitad, probar una reducción local demostrable. Para intercambio real, reducir primero dentro de cada Wave32 y combinar parciales o máscaras en LDS en regiones convergentes, con el mínimo de fases de publicación/lectura que permita la prueba. Compartir un resultado o una barrera entre operaciones independientes solo si sus ventanas de vida y el grafo de dependencias lo permiten. Aplicar esta ruta a operaciones con orden de reducción probado. Preservar selección de primer lane, máscara EXEC, permutas, orden y precisión de coma flotante, LDS del invitado y vida de lanes auxiliares.
- **Impacto, riesgos y validación.** El ahorro se acota por los digests demostrados; los 15,3 ms de dispatch históricos no miden la emulación Wave64. Medir duración, warps elegibles, registros, LDS, spills y esperas de barrera/memoria. Validar DXIL y PSO en el hardware, comparar resultados de operaciones sintéticas con un intérprete de Wave64 o la ruta exacta, incluyendo máscaras parciales, divergencia, convergencia y NaN. Repetir con iluminación bajo el agua y partículas. Barreras divergentes pueden colgar la GPU, como advierte la ruta actual. Conservar fallback por digest y política en la clave de caché. **Archivos:** `victory-shader/src/{ir,structure,resource}.rs`, `emit/{mod,lower,wave,wave64_tests}.rs`, `emit/bitcode/opt.rs`, `victory-gpu/src/shader_cache.rs`. [Perfilador de shaders y causas de espera de NVIDIA](https://docs.nvidia.com/nsight-graphics/UserGuide/shader-profiler.html)

### P3. Eliminar copias de alias de luz cuando D3D12 lo permita

- **Oportunidad acotada.** `resource::alias_of` identifica el mismo contenido de luz expuesto como escritura `R32_UINT` y muestreo `R9G9B9E5`. La detección de casting relajado ya existe. Probar una textura sintética con un único recurso, formatos declarados al crear mediante `ID3D12Device10`, validación de soporte por uso y transiciones correctas. Verificar 2D, mips, arrays y 3D según cobertura. La capacidad general anunciada por el driver no comprueba esa pareja de vistas ni garantiza una ruta rentable. Mantener el camino de dos recursos para combinaciones rechazadas, escritura de RTV incompatible y geometrías distintas.
- **Impacto y archivos.** Los ~2,4 ms históricos corresponden a toda la categoría y dan el orden de magnitud que se debe revalidar. Comparar texel/espectro HDR, filtrado, iluminación y tiempo de las regiones, con capa de depuración y detección de pérdida de dispositivo. Involucra `victory-gpu/src/{resource,draw,host,device}.rs` y la captura/reproducción de recursos. [Opciones 12 de D3D12](https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_feature_data_d3d12_options12)

### Orden de ejecución y criterios para aprobar cambios

1. **Instrumentación y replay primero.** Emparejar registros de Series S y Series X con el mismo commit, perfil de salida, caché y ventana temporal. Confirmar que el diagnóstico no cambia el orden ni el número de envíos y que el mismo trabajo se reproduce. Capturar el mínimo que resuelva cada hipótesis. Verificar espacio en el volumen del artefacto y del log antes de cada captura nueva.
2. **Dos prototipos independientes.** Una familia mesh con bindings como datos y una familia de memoria con generaciones. Cada variante en un commit separado y opt-in. Dejar P2 condicionado al coste de los shaders medidos. P3 es un ensayo aislado, a decidir por soporte exacto y coste. Como criterio de descarte temprano, cada piloto P1 debe aportar varios milisegundos repetibles en la ruta a la que apunta o demostrar cobertura escalable bajo las mismas invariantes. Extrapolaciones y sus supuestos se registran como hipótesis.
3. **Validación en el portátil.** Alternar A/B al menos tres pares, con caché estabilizada, mismo guardado y recorrido, misma salida y modo DLSS, FG desactivado y estado térmico comparable. Registrar FPS nativos, tiempo medio, p95/p99 sobre intervalos individuales, frecuencia de superar 33,33 ms, ruta crítica CPU/GPU y esperas, colas, bytes y presupuesto local/no local, memoria comprometida y defectos visuales. Mantener referencia de arranque frío por separado. Validar también sesión larga, cambios de escena, agua, partículas, sombras, reaparición de recursos y presión de memoria. Contrastar latencia de entrada por separado si cambia la profundidad de cola.
4. **Aceptación.** Cada cambio debe superar la variación de la referencia, mantener calidad y corrección y sobrevivir a la prueba larga. Para declarar 30 FPS estables, exigir al menos 30 FPS nativos y p95 de presentación ≤33,33 ms en los recorridos acordados, informar p99 y los fallos, y descontar solo las cargas previamente delimitadas. Verificar el conjunto porque puede trasladar el cuello de botella. **Estado al cerrar esta fase:** diseños e hipótesis documentados, con evidencias de Git y registros. Los prototipos y sus mejoras están pendientes de medición.

## 11. Implementación y verificación arquitectónica (`rtx4060-arch-exp`, Fases P0–P3 + CPU Submitting)

Todos los prototipos arquitectónicos de la sección 10 se desarrollaron en la rama experimental `rtx4060-arch-exp` (partiendo de `dbbc362`), manteniendo intacta `rtx4060-laptop` como referencia estable de Ronda 5. Todas las pruebas se ejecutaron en el hardware objetivo (**i7-13620H**, **RTX 4060 Laptop 8 GB**, **32 GB DDR4**, Windows x64) con **Frame Generation desactivado**, `VICTORY_CACHE_DIR=D:\FoxhoundCache` (83.845 pipelines precalentados con `victory warm` para `BINDLESS=0` y `BINDLESS=1`) y sin modificar el ejecutable original.

### 11.1 Commits implementados en `rtx4060-arch-exp`

1. `8f791d4` — `diag(p0)`: Instrumentación de bajo coste (`VICTORY_P0_CENSUS=1` + `VICTORY_GPU_TIMING=async`).
2. `b211aa7` — `feat(p1-cpu)`: Ruta rápida de coherencia lock-free por generación de página (64 KiB) y región (4 MiB) + `CleanStamp` seqlock + `AskCache` selectivo (`VICTORY_COHERENCE_GEN=1`, verificador `VICTORY_COHERENCE_VERIFY=1`).
3. `52da5c4` — `feat(p1-gpu)`: Empaquetado de bindings variables por registro en `ExecuteIndirect` multi-registro dentro del pase `clamp` existente (`VICTORY_INDIRECT_DATA_MERGE=1`, sin dispatches ni barreras extra, pool `DATA_BATCH_POOL` de 96 KiB, validado con prueba GPU WARP `warp_data_merge_packs_distinct_bindings_per_record`).
4. `3021ec5` — `feat(p3-gpu)`: Casting de formato relajado cero-copias vía `ID3D12Device10::CreateCommittedResource3` (`VICTORY_RELAXED_ALIAS=1`, `[R32_UINT, R9G9B9E5_SHAREDEXP, R32_FLOAT, R32_SINT]`, unificando estado vía `Arc<HostTexture>` compartido; validado en RTX 4060 real con `relaxed_alias_r32_uint_to_r9g9b9e5_zero_copy` para `flags=0x4` y `0x5`).
5. `cbb3c7b` — `feat(p1-cpu,p3-gpu)`:
   - `VICTORY_GUARD_FIRST=1`: ejecuta `guard_ahead` (`MEM_MAPPED`, `watched == GUARDED`) en un hilo dedicado en P-cores (`victory-guard`) en paralelo con `victory-ask` (`MEM_PRIVATE` `GetWriteWatch`, mutuamente excluyente) y `card_steps`.
   - `VICTORY_SMART_BARRIERS=1`: inspecciona `D3D12_BARRIER_GROUP` reales en `thin.rs` para omitir `UAV_BARRIER(NULL)` globales redundantes en transiciones de texturas no-UAV (ya emitidas por `HostList::transition_copy`), preservando conservadoramente toda barrera UAV/COMMON/COPY_DEST.
6. `95b980f` — `feat(p1-gpu)`: `VICTORY_BINDLESS_ROOT_SRVS=1` (`victory-shader` + `victory-gpu`): sustituye parámetros root SRV de 1 vista en tablas de descriptores por índices de 32 bits en `ResourceDescriptorHeap[user_data]` (`USER_ROOT_SRV_SLOT = 0x107`), manteniendo el **100 % de la comprobación de límites de PR #493** (291/291 pruebas de `victory-shader` en verde) y desbloqueando el agrupado seguro de `ExecuteIndirect` sin TDR.
7. `a12e252` — `feat(p4c-cpu)`:
   - `VICTORY_SPLIT_PRELUDE=1`: calcula las transiciones de estado secuencialmente en el hilo `submitting` (`PreludePlan`, sin llamadas D3D12) y traslada la grabación D3D12 de los preludes (`allocator.Reset`, `list.Reset`, `ResourceBarrier`, `CopyTextureRegion`, `Close`) al hilo `victory-send` (`Handoff`, que disponía de ~37 ms libres/frame), reteniendo la vida de cada `Prelude` en `Flight::preludes` (`OwnedPreludes`).
   - Recorrido único fusionado en `copy_spans_with_guarded` / `copy_spans_with_card_reads` y `refresh_front` indexado directamente por `spans_at` (elimina `Vec<Touch>` y la segunda tabla hash `ByCopy` + caché 1-entrada `last_ahead` en `Batch::add`).
   - Reparto atómico lock-free en `land::Pool` (10/10 pruebas `land::` + `written_spans_tests` OK).

### 11.2 Censo P0 y validación GPU asíncrona (`VICTORY_GPU_TIMING=async`, Series S Perf)

Medición directa de tiempos GPU sin serializar listas (`diag`, `--features victory/diagnostics`):

| Categoría GPU (Series S Perf) | Base P0 (`p0-ss-perf2`) | Pila completa (`p3b-gpu-full`) | Cambio |
|---|---:|---:|---:|
| **Total GPU por frame** | **44,6 ms** | **39,9 ms** | **-4,7 ms (-10,5 %)** |
| `indirect` (comandos / frame) | 26,1 ms (4.502 cmds) | **23,2 ms (1.379 cmds)** | **-2,9 ms (-11,1 %), -3.123 llamadas (-69,4 %)** |
| `alias copy` (`R32_UINT→R9G9B9E5`) | 1,65 ms (82,6 cmds) | **0,00 ms (0 cmds)** | **-1,65 ms (-100 %, 59/59 texturas cero-copias)** |
| `dispatch` | 11,2 ms (1.079 cmds) | 11,2 ms | Neutro (dominado por cómputo del título) |
| `mesh` directo | 4,1 ms (814 cmds) | 4,1 ms | Neutro |
| `draw` / `indexed` / `copy` | 1,5 ms | 1,4 ms | Neutro |
| Barreras UAV globales del título / frame | 840 | **216** | **-74,2 % (`VICTORY_SMART_BARRIERS=1`)** |
| Familia mesh top `fd08d25a` | 2,69 ms (40 cmds) | **1,01 ms (3 cmds)** | **-62,5 %** |

**Conclusión P0→P3b en GPU:** La GPU bajó por debajo de los 40 ms (`39,9 ms`, ~25 FPS de techo GPU en Series S Perf), dejando al hilo CPU `submitting` como cuello de botella principal.

### 11.3 Ablación controlada en `dist` PGO (selección de configuración campeona)

Tras entrenar un perfil PGO fresco sobre toda la pila arquitectónica (`target\pgo-data-arch\merged.profdata`: 18 `.profraw`, 59.766 funciones, 306.991 bloques, **73,4 mil millones de conteos**) y compilar `dist` + Fat LTO + `CGU=1` + `target-cpu=native` (`build-launcher.ps1 -Package -PgoProfile`), la ablación en Series S Perf (`WarmupSeconds 20`, `MeasureSeconds 35`) aisló el efecto individual de cada switch:

| Corrida (`dist` PGO, Series S Perf) | FPS | Media ms | p95 ms | SubMs | Ask ms | Und ms | Ref ms | Pend | Decisión |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `abl-gpu-only` (`RELAXED_ALIAS+SMART_BARRIERS+BINDLESS+DATA_MERGE+SPLIT_PRELUDE`, `h50`) | 13,79 | 72,50 | 97,3 | 63,37 | 10,71 | 7,97 | 18,22 | 134,7 | Base GPU+Prelude |
| `abl-plus-coh` (+ `VICTORY_COHERENCE_GEN=1`) | 13,56 | 73,72 | 104,3 | 62,90 | **13,89 (+3,18)** | 7,43 | **16,24 (-1,98)** | 86,1 | **Desactivado por defecto en `dist` PGO** (`+3,18 ms` en `Ask` supera `-1,98 ms` en `Ref`) |
| `abl-plus-gf` (+ `VICTORY_GUARD_FIRST=1`, `h50`) | 13,64 | 73,32 | **92,9** | 65,45 | 10,28 | 7,55 | 20,56 | 42,4 | **Mantenido** (mejor p95 y worst `117,5 ms`) |
| `abl-gpu-h0` (`gpu-only` + `VICTORY_GUARD_HOT=0`) | 14,84 | 67,39 | 94,6 | 58,33 | 9,83 | **6,20** | 17,15 | 1,4 | **Mantenido** (reduce `SEND_OWN` -35 % y páginas de heap -50 %) |
| `cand-h0-nogf` (`Pend=0`, sin `GUARD_FIRST`) | 14,80 | 67,57 | 96,0 | 57,35 | 10,01 | 5,92 | 16,91 | 0,0 | Comparación directa |
| **`cand-h0-gf`** (`Pend=0`, **+ `GUARD_FIRST=1`**) | **14,85** | **67,35** | **93,1** | **56,45** | **8,38 (-1,63)** | 6,45 | 17,05 | **0,0** | **Configuración campeona** (`>100 ms`: `35 → 21`, -40 %) |

### 11.4 Experimentos descartados o revertidos

- **`VICTORY_ROOT_SRV_DIRECT=1` (Descartado / Inseguro):** Regresión de `+5,2 ms` GPU en `p3-diag-off` (`26,1 → 31,3 ms`), `-1,0 FPS` en `release` y un **GPU Device Removed (TDR)** real al retirar las comprobaciones de límites de PR #493. Reemplazado por `VICTORY_BINDLESS_ROOT_SRVS=1` (100 % seguro, 0 TDR, `-2,9 ms` GPU).
- **`VICTORY_GUARD_HOT=150` (Descartado):** Amplificó las recopias en los ~20 envíos/frame (`SEND_OWN` `33,9 → 82,0 MB/f`, páginas de heap `653 → 1.727`), cayendo a `11,75 FPS` (`SubMs = 78,3 ms`). La dirección opuesta (`VICTORY_GUARD_HOT=0`) recortó tráfico y mejoró FPS.
- **`hot_spin` + afinidad P-cores en `victory-under` / `victory-records` (`land.rs`, Revertido):** En `p4c-full-hot0`, mantener 5 hilos `victory-under` girando a prioridad `AboveNormal` sobre los mismos 6 P-cores físicos que `victory-wide-0..5` causó sobresuscripción (`refreshes` `+6,5 ms`, `planning` `+2,1 ms`). Revertido conservando únicamente el cursor atómico lock-free.
- **`VICTORY_COHERENCE_GEN=1` (Dejado opt-in / OFF por defecto):** Positivo en `--release` (`+3,25 %` a `+5,12 %`), pero en `dist` PGO donde `nothing_new_in` en 7 hilos ya es muy rápido, actualizar generaciones por página en `ask_once` añade `+3,18 ms` a `Ask` frente a `-1,98 ms` ahorrados en `Ref`.

### 11.5 Verificación final A/B alternada en `dist` PGO (Frame Generation OFF, `Pend = 0`)

Todas las corridas usan el binario final `target\dist\dist\victory.exe` (`target\foxhound-windows-x64`), `WarmupSeconds 25`, `MeasureSeconds 60`, **Frame Generation OFF**, comparando **A = Base Ronda 5** (nuevos switches OFF, `GUARD_HOT=50`) frente a **B = Pila campeona `rtx4060-arch-exp`** (`RELAXED_ALIAS=1`, `SMART_BARRIERS=1`, `BINDLESS_ROOT_SRVS=1`, `INDIRECT_DATA_MERGE=1`, `SPLIT_PRELUDE=1`, `GUARD_FIRST=1`, `GUARD_HOT=0`).

#### Serie S + DLSS Performance (1440p, FG OFF) — 3 pares A/B alternados estrictos

| Corrida | FPS | Media ms | Mediana | p95 ms | p99 ms (1% low) | Worst ms | >100 ms | Ind / Prep | SubMs (SplitPre) | GPU Util / W | VRAM avg | Commit mín. |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---|---:|---:|
| `final-ss-perf-A1` (Base) | 13,22 | 75,62 | 74,6 | 100,2 | 129,4 (7,73) | 166,4 | 95 | 3763 / 29,3 | 65,29 (0,00) | 97,1 % / 46,7 W | 6.935 MiB | 2.082 MiB |
| `final-ss-perf-B1` (Arch) | **14,89** | **67,15** | **66,9** | **98,8** | **120,9 (8,27)** | **154,2** | **84** | 3709 / 28,9 | **57,05 (4,21)** | 94,6 % / 47,4 W | **6.613 MiB** | **2.763 MiB** |
| `final-ss-perf-A2` (Base) | 13,15 | 76,06 | 75,2 | 100,6 | 134,5 (7,43) | 312,7 | 80 | 3738 / 29,1 | 65,65 (0,00) | 94,5 % / 45,7 W | 6.832 MiB | 2.553 MiB |
| `final-ss-perf-B2` (Arch) | **14,80** | **67,56** | **66,4** | **94,7** | **124,6 (8,03)** | **135,8** | **58** | 3745 / 27,5 | **57,35 (4,25)** | 96,1 % / 47,1 W | **6.595 MiB** | **2.862 MiB** |
| `final-ss-perf-A3` (Base) | 13,66 | 73,19 | 73,8 | 97,2 | 125,8 (7,95) | 248,9 | 69 | 3780 / 29,0 | 64,18 (0,00) | 95,9 % / 45,2 W | 6.834 MiB | 2.782 MiB |
| `final-ss-perf-B3` (Arch) | **15,28** | **65,47** | **64,8** | **95,7** | **122,4 (8,17)** | **145,7** | **61** | 3706 / 29,1 | **55,85 (3,74)** | 93,5 % / 52,1 W | **6.606 MiB** | **2.860 MiB** |
| **Media A (3 corridas)** | **13,34** | **74,96** | **74,5** | **99,3** | **129,9 (7,70)** | **242,7** | **81,3** | 3760 / 29,1 | **65,04** | 95,8 % / 45,9 W | 6.867 MiB | 2.472 MiB |
| **Media B (3 corridas)** | **14,99** | **66,73** | **66,0** | **96,4** | **122,6 (8,16)** | **145,2** | **67,7** | 3720 / 28,5 | **56,75 (4,07)** | 94,7 % / 48,9 W | **6.604 MiB** | **2.828 MiB** |
| **Delta B vs A** | **+1,65 (+12,34 %)** | **-8,23 ms** | **-8,5 ms** | **-2,9 ms** | **-7,3 ms (+6,0 %)** | **-40,2 %** | **-16,8 %** | Escena igual | **-8,29 ms** | GPU más fresca | **-263 MiB** | **+356 MiB** |

#### Serie S + DLSS Balanced y Serie X + DLSS Balanced (1440p, FG OFF)

| Perfil / Corrida | FPS | Media ms | Mediana | p95 ms | p99 ms (1% low) | Worst ms | >100 ms | Ind / Prep | SubMs (SplitPre) | VRAM avg | Commit mín. |
|---|---:|---:|---:|---:|---:|---:|---:|---|---:|---:|---:|
| Series S Bal — `final-ss-bal-A` (Base) | 13,53 | 73,94 | 73,5 | 101,8 | 134,5 (7,43) | 173,1 | 95 | 3742 / 26,9 | 64,09 (0,00) | 6.969 MiB | 1.867 MiB |
| **Series S Bal — `final-ss-bal-B` (Arch)** | **14,83 (+9,6 %)** | **67,43 (-6,51 ms)** | **66,5** | **92,9 (-8,9)** | **118,0 (8,47, +14 %)** | **145,7** | **46 (-51,6 %)** | 3766 / 27,3 | **57,09 (4,56)** | **6.668 MiB (-301)** | **2.318 MiB (+451)** |
| Series X Bal — `final-sx-bal-A` (Base, intento 1) | *OOM warmup* | — | — | — | — | — | — | — | — | — | `E_OUTOFMEMORY` |
| Series X Bal — `final-sx-bal-A2` (Base, intento 2) | 11,11 | 90,04 | 86,2 | 134,2 | 192,0 (5,21) | 216,2 | 236 | 4121 / 32,5 | 63,28 (0,00) | 7.930 MiB (saturada) | 687 MiB |
| **Series X Bal — `final-sx-bal-B` (Arch)** | **11,67 (+5,0 %)** | **85,65 (-4,39 ms)** | **81,1** | **125,7 (-8,5)** | **175,6 (5,69, +9,2 %)** | **200,1** | 243 | 4176 / 32,5 | **59,82 (3,28)** | **7.536 MiB (-394)** | **1.128 MiB (+441)** |

*(Nota metodológica: la referencia histórica `r5-ss-perf` de 15,42 FPS en Ronda 5 se midió antes de que el corte de escena alcanzara la vista pesada de `3.740–3.780` indirects y `29` envíos/frame; en igualdad estricta de escena, caché precalentada `Pend=0` y ventana `Warmup 25 s / Measure 60 s`, el salto real verificado de `rtx4060-arch-exp` sobre Ronda 5 es de **`13,34 → 14,99 FPS` (+12,34 %, -8,23 ms/frame)** en Series S Performance, **`13,53 → 14,83 FPS` (+9,6 %, -6,51 ms/frame)** en Series S Balanced y **`11,11 → 11,67 FPS` (+5,0 %, -4,39 ms/frame, -394 MiB VRAM)** en Series X Balanced, con **0 crashes, 0 TDR y 0 errores DXIL**.)*

### 11.6 Evaluación honesta frente al objetivo de 30 FPS nativos (33,33 ms)

- **Estado actual frente al presupuesto de 33,33 ms:**
  - **GPU (Series S Perf):** `39,9 ms` en `VICTORY_GPU_TIMING=async` (ya a **~6,6 ms** de 33,33 ms tras eliminar `-4,7 ms` con `BINDLESS_ROOT_SRVS + INDIRECT_DATA_MERGE + RELAXED_ALIAS + SMART_BARRIERS`).
  - **CPU `submitting` (Series S Perf):** **`56,75 ms`** (`-8,29 ms` sobre Ronda 5), todavía a **~23,4 ms** del presupuesto de 33,33 ms (`p95 = 96,4 ms`, 100 % de los frames por encima de 33,33 ms).
  - **Espacio libre al cierre:** `C:` **2,77 GB libres**, `D:` **48,38 GB libres** (sin cambios de configuración de Windows).
- **Por qué no se alcanzan aún 30 FPS nativos y qué se requiere para cerrar la brecha restante:**
  1. **Reducir `submitting` de `56,7 ms` a `<28 ms` (-29 ms CPU):** El coste dominante ya no es la sobrecarga de llamadas D3D12 ni los preludes, sino el **modelo de coherencia de memoria unificada por copia espejo**: `refreshes` (`~17 ms`), `asking the write watch` (`~8,4 ms`), `planning card_steps` (`~7,7 ms`), `merge_under_writes` (`~6,5 ms`) y `card_take` (`~6,2 ms`). Bajar de ~30 ms exigirá sustituir copias CPU↔GPU de regiones completas (como el heap de 174 MiB refrescado 21×/frame) por un **índice real de páginas sucias impulsado por productor** (tanto CPU→GPU sin `GetWriteWatch` sobre cientos de MB como GPU→CPU por bitmaps de escritura UAV en lugar de 420 pases de hash/comparación) y/o **memoria compartida persistente (`CUSTOM_HEAP` / ReBAR)** para buffers de solo lectura/escritura frecuente.
  2. **Reducir GPU de `39,9 ms` a `<30 ms` (-10 ms GPU):** Los dos bloques restantes son el **trabajo efectivo dentro de los 1.379 `ExecuteIndirect` restantes** (`23,2 ms`, que requeriría fusión por cohorte de mesh shaders / `Multi-Draw` a nivel de workgroup para eliminar sub-ocupación de los 24 SMs de Ada) y los **1.079 `dispatch` compute** (`11,2 ms`, donde la especialización P2 de Wave64→Wave32 en los 5–10 shaders compute más calientes puede recortar barreras LDS y tráfico de registros).
- **Paquete listo para pruebas interactivas:** `<REPO_ROOT>\target\foxhound-windows-x64` (`victory.exe` `dist` + Fat LTO + PGO + Raptor Lake nativo) y `scripts/play-foxhound.ps1` actualizado en `rtx4060-arch-exp` con todos los switches ganadores activados por defecto.

## 12. Profundidad y coste de los dibujos indirectos en la rama de estabilidad

La última pasada usó Series S, DLSS Balanced, Frame Generation desactivado y agrupación indirecta activada. Se observó menos distorsión en la radio y buena respuesta del mando. Los defectos de imagen del rostro menguaron con el tiempo, aunque siguieron apareciendo. Cerca del cierre, una muestra del juego fue de 87,2 ms por fotograma (11,5 FPS), con 42,0 ms de preparación y 20,4 ms de copias dentro de esa preparación. La muestra de agrupación cercana registró 6.975 dibujos en 1.939 ejecuciones indirectas. Las cargas de escena de esta pasada y de la anterior fueron distintas, por lo que sus FPS no permiten aislar el efecto de agrupar.

| Cambio | Hallazgo comprobado | Impacto esperado y riesgo |
| --- | --- | --- |
| `36d3dbf` en `crates/victory-gpu/src/draw.rs` | La preparación borraba el estado de profundidad antes de que la continuación del grupo consultara si debía pasar a lectura simultánea de profundidad y shader. El estado se conserva mientras el grupo pueda continuar. Una transición necesaria inicia un grupo nuevo. | Corrige una ruta de acceso a profundidad. Puede aumentar las ejecuciones indirectas en los cambios de estado. La relación con los parpadeos concretos sigue pendiente de comprobar en juego. |
| `cb9f979` en el mismo archivo | Cada dibujo apto para agrupar reservaba un vector en el heap para un paquete que cabe en el límite de 192 bytes de la firma. Ahora usa la capacidad en pila de `Few`, con su respaldo dinámico para excesos. | Reduce trabajo de CPU por dibujo sin cambiar el formato de la firma, los datos enviados o la cola de presentación. El impacto en frametime sigue pendiente de medir. |

Las pruebas de `victory-gpu` dieron 480 aprobadas, 37 omitidas y cero fallos, incluidas la prueba nueva de transición de profundidad y la prueba WARP de empaquetado indirecto. Para la comparación en la RTX 4060 Laptop, repetir desde el mismo guardado con la misma configuración y caché, observando el rostro, la mano al abrir el teléfono, los edificios y la radio al conducir. Medir ventanas iguales tras la carga y registrar FPS nativos, p95/p99 de frametime, conteo de picos sobre 100 ms, tiempo de preparación y cantidad de ejecuciones indirectas. La imagen y los FPS de esta compilación requieren esa validación.

### 12.1 Resultado en juego y restauración

El usuario observó menos parpadeo en personas y una ligera mejora de nitidez. También reportó suelo morado durante uno o dos minutos, más vehículos verdes, aparición más lenta de texturas y peor fluidez. En los primeros 30 segundos tras la primera muestra de al menos 4.000 dibujos por fotograma, el pico pasó de 422,1 ms (91 de 363 fotogramas por encima de 100 ms) a 621,4 ms (86 de 375). En las últimas 12 muestras con esa carga mínima, los promedios de FPS fueron 10,56 y 10,88. Las sesiones no incluyen marcas de un recorrido sincronizado. Los datos muestran un pico mayor en esta ventana, con resultados insuficientes para atribuir la diferencia de FPS a un cambio concreto. El registro de la ronda experimental llegó al guardado de la biblioteca de pipelines sin mostrar un fallo de memoria o de dispositivo.

Se restauró el binario `dist` con PGO de `73997f4` en la ruta operativa y se verificó su SHA-256 `D92BE28DDAC9D5DF4A171773D0F576554CD7EBE2616527A47409244BB6A60B71`. Los commits `2168d24` y `c5780b9` devuelven el código operativo a esa revisión. El experimento queda disponible en Git y en `target/indirect-depth-package`. La restauración no requirió reconstruir, borrar cachés ni tocar el ejecutable del juego.

La causa de los colores sigue abierta. Los registros solo cuentan texturas en espera y accesos a regiones sin mapear de forma agregada. Para aislarla, probar el cambio de profundidad y el de empaquetado por separado, con el mismo guardado, configuración y recorrido. Si reaparece el defecto, correlacionar el descriptor visible con su textura, el momento de la copia y la finalización de los envíos que aún podrían leer el descriptor anterior. Ambos perfiles mantuvieron `VICTORY_SHOW_NEW_LATER` y `VICTORY_TABLED_REREAD`. La publicación diferida del descriptor protege de fallos de página en la GPU y debe conservarse al investigar.

## 13. Fidelidad, streaming y audio desde la compilación restaurada

### 13.1 Picos y presión observados

Ventanas de unos 30 s. El tramo inicial empieza en la primera muestra de al menos 4.000 dibujos por fotograma. El final corresponde a los últimos 30 s del registro. Son fases de cada sesión sin un recorrido sincronizado. El registro antiguo da el conteo exacto sobre 100 ms. Para 200 y 400 ms solo permite contar ventanas cuyo máximo supera el umbral. Se conservó la caché en las tres sesiones. «Inicial» se refiere al arranque y a la primera residencia de la escena en el proceso.

| Pasada | Fase | Fotogramas | >100 ms | Ventanas >200 ms | Ventanas >400 ms | Máximo |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Corrección UAV, agrupación desactivada | Inicial | 419 | 79 | 2 | 2 | 510,1 ms |
| Corrección UAV, agrupación desactivada | Final | 397 | 72 | 0 | 0 | 176,0 ms |
| Referencia restaurada con DSP y agrupación | Inicial | 363 | 91 | 4 | 1 | 422,1 ms |
| Referencia restaurada con DSP y agrupación | Final | 341 | 110 | 2 | 0 | 258,9 ms |
| Profundidad y empaquetado juntos | Inicial | 375 | 86 | 1 | 1 | 621,4 ms |
| Profundidad y empaquetado juntos | Final | 328 | 110 | 3 | 1 | 847,0 ms |

En la ventana de 621,4 ms siguieron apareciendo texturas en cola (8.771) y cuatro pipelines en creación según el contador de dibujos omitidos. El presupuesto DXGI local anotado era de 7.004 MB. La cola calculó 5.855 MB frente a un umbral de 6.303 MB. El hilo `submitting` promedió 60,6 ms, con 24,2 ms en refrescos y 7,5 ms en write-watch. En esa misma ventana, 11.832 de 12.983 peticiones de refresco quedaron clasificadas como incapaces de producir una copia. Son medias de ventana. Todavía no atribuyen los 621,4 ms a una operación concreta. Los registros de la pasada anterior también muestran tirones tardíos con cero pipelines en creación, por lo que el diagnóstico debe separar disponibilidad de PSO, residencia y sincronización de memoria. La carga progresiva que observó el usuario es compatible con una cola de recursos que sigue trabajando, aunque los contadores agregados no identifican los materiales defectuosos.

### 13.2 Experimentos aislados

Paquete `dist` PGO separado. Todas las opciones nuevas de renderizado empiezan desactivadas. Las pasadas se ejecutan secuencialmente desde el mismo guardado y con el mismo binario experimental, caché, resolución, Series S y DLSS Balanced, con Frame Generation apagado. Separa una ventana inicial y una segunda tras repetir el recorrido, sin vaciar cachés. `-BenchmarkBinary` permite conservar el binario operativo y registra la huella probada.

| Variante | Ajustes específicos | Qué comprueba |
| --- | --- | --- |
| Control | `VICTORY_INDIRECT_DATA_MERGE=0` | Si los defectos y picos aparecen con la agrupación de datos fuera de la ruta. |
| Referencia experimental | `VICTORY_INDIRECT_DATA_MERGE=1` | Comportamiento de la agrupación antes de los dos cambios revertidos. |
| Profundidad | Referencia más `VICTORY_INDIRECT_PRESERVE_DEPTH=1` | Efecto aislado de `36d3dbf`, incluido el coste de abrir grupos nuevos. |
| Empaquetado | Referencia más `VICTORY_INDIRECT_INLINE_PAYLOAD=1` | Efecto aislado de `cb9f979`. La prueba de unidad verifica las mismas palabras con ambos almacenamientos y tras reintentos. |
| Barrera de textura | Referencia más `VICTORY_ORDER_INDIRECT_TEXTURE_BARRIERS=1` | Emite un grupo retenido antes de grabar una transición real de textura. El log cuenta cuántos grupos se adelantaron. |

En `draw.rs`, `fill_data_payload` prepara tablas de la siguiente ejecución mientras existe un `ExecuteIndirect` aún retenido. `list.rs::ensure_transition` graba directamente una barrera tras actualizar `HostList::transition_copy`. El cambio de estado aumenta la época, pero no emite el grupo por sí solo. De ese modo la barrera puede entrar antes del grupo anterior. El experimento corrige ese orden en la ruta común y puede reducir la longitud de los grupos. Falta verificar si el recorrido activa esa ruta, si cambia el parpadeo o los colores, y si hay otros caminos equivalentes en gemelos de profundidad o descriptores. Un resultado visual que persista con el control exige seguir el descriptor y la generación de su recurso hasta la copia, su publicación y la primera lectura. Esto incluye caras, edificios, iluminación de la mano con el teléfono, suelo y carrocerías. [Estados y barreras de Direct3D 12](https://learn.microsoft.com/en-us/windows/win32/direct3d12/using-resource-barriers-to-synchronize-resource-states-in-direct3d-12)

### 13.3 Audio y siguiente objetivo de CPU

La corrección DSP permanece activa. `VICTORY_XMA_TIMING=1` añade máximos por segundo de espera por el estado XMA, duración del trabajo de decodificación y pausa del hilo. También cuenta pasadas y pausas de al menos 8 ms. El decodificador mantiene su espera de 2 ms, prioridad y tamaño de bloque. La reproducción final pasa por XAudio2 de Windows, de modo que la telemetría XMA por sí sola no confirma una interrupción del dispositivo. El equipo ofrece el perfil `Audio` de Windows Performance Recorder para una captura diagnóstica separada, con los tiempos de la distorsión y los contadores de CPU. [Captura ETW de incidencias multimedia](https://learn.microsoft.com/en-us/windows-hardware/test/wpt/optimizing-windows-devices-for-multimedia-experiences-exercise-2)

Para recuperar margen hacia 33,33 ms, el siguiente candidato de CPU es reutilizar el resultado negativo de búsquedas de memoria sucia dentro de una misma generación de escrituras, agrupando por copia y rango antes de planificar envíos. La invalidación tiene que incluir las escrituras de CPU y GPU, cambios del mapa, alias y vuelos pendientes. El experimento debe medir peticiones evitadas, bytes efectivamente copiados, tiempo del hilo `submitting`, memoria comprometida y defectos de coherencia. El ritmo de subida de texturas depende también de cuándo un descriptor puede hacerse visible. Adelantar o reordenar publicaciones requiere verificar que todas las copias necesarias hayan terminado y que ningún envío siga leyendo la versión anterior. Ninguna de estas hipótesis de rendimiento se ha promovido al binario operativo.

### 13.4 Primera pasada marcada en la RTX 4060 Laptop

Control sin agrupación, registro `target/texture-control-20261202-011430`. En el primer minuto desde «inicio» (06:17:08 UTC), 57 ventanas completas cubrieron 59,80 s y 678 fotogramas (11,34 FPS nativos). Hubo 222 fotogramas por encima de 100 ms, 8 por encima de 200 ms y 2 por encima de 400 ms. El máximo fue 551,9 ms. Así se confirma que la agrupación de datos no es condición necesaria para esos tirones. El muestreo de memoria llegó a 47.138 MiB comprometidos de 47.308 MiB, con solo 170 MiB de margen y 22.324 MiB privados de FoxHound. En la misma muestra quedaban 544 MiB de RAM física disponible. Por la cadencia de muestreo, esas cifras no identifican por sí solas el causante de un fotograma concreto. El título cerró normalmente. No se cambió la configuración de paginación.

En el minuto marcado, el máximo XMA de espera por el bloqueo fue 2 ms. El máximo de trabajo por pasada fue 41 ms y el máximo de pausa del hilo fue 24 ms. Las ventanas de audio más cercanas a los picos gráficos de 508,5 y 551,9 ms mostraron pasadas de 7 y 10 ms, con pausas de 3 ms ambas. Esto muestra retrasos propios del decodificador y ningún retraso XMA comparable cerca de esos dos picos. La reproducción final requiere una marca de distorsión del usuario y, si procede, una traza del dispositivo. El juego operativo conserva su hash previo y el ajuste de entrada.

### 13.5 Fallo de la referencia con agrupación y correcciones de memoria

La referencia agrupada `target/texture-referencia-20261202-012037` activó la agrupación y dejó apagados los experimentos de profundidad, empaquetado y orden de barreras. Terminó antes de poder marcar el recorrido. El mínimo observado fue 103 MiB de memoria comprometible y 528 MiB de RAM física disponible. Se registraron fallos `0x8007000E` al reservar búferes de subida de 4 MiB y preparar el clamp por lotes. El clamp individual también falló en `D3DCompile` con `0x8007000E`. Después la GPU devolvió `DXGI_ERROR_DEVICE_HUNG` (`0x887A0006`) sin breadcrumbs. El orden temporal confirma agotamiento de recursos durante las reservas. El error del dispositivo todavía no identifica el comando concreto ni atribuye el cierre a un defecto de textura.

- `2159554` añade `VICTORY_PREWARM_INDIRECT_CLAMPS=1`, que inicializa al crear el dispositivo los mismos clamps internos que usaría la partida. Es compilación local de shaders auxiliares de FoxHound, distinta de traducir los shaders del juego a DXIL o recuperar sus PSO. Riesgo medible de un arranque algo más largo. Validar que el log marque `single`, `batched` y `data_merge` preparados antes de la carga de la escena.
- `8c79aef` corrige la contabilidad del estado de los argumentos indirectos. `open_batch` adelantaba la reserva del destino a la preparación del clamp. Si después fallaba el payload o el fallback, `batches_common` podía cerrar con una transición desde `INDIRECT_ARGUMENT` para un destino al que no se había grabado ese uso. Ahora el destino se reserva después de resolver el shader y el payload. La ruta de fallo retiene las comprobaciones. Esta secuencia es reproducible al leer el código. Su relación con el `DEVICE_HUNG` observado sigue pendiente de reproducir con validación de D3D12.
- `6fc2617` añade `VICTORY_COMPACT_SCRATCH=1`. Bajo presión usa tamaños de reserva de 256 KiB a 4 MiB según la solicitud, manteniendo el tamaño de cada carga, la alineación y la vida útil de GPU. Reduce el espacio comprometido sin usar dentro de cada reserva, con el posible coste de más objetos que administrar. Validar margen de compromiso, fallos de subida, tiempo de carga, picos y FPS antes de adoptarlo.

El paquete de validación conserva las opciones nuevas como optativas. Para recuperar la referencia agrupada, la primera pasada de estabilidad activa precarga y reservas compactas. Si llega al guardado, las comprobaciones de profundidad, empaquetado y orden se comparan después sobre esa misma base de memoria. La variante de control se repite con los mismos ajustes de memoria y la agrupación desactivada. Se conservan el binario operativo anterior, la corrección DSP, `D:\FoxhoundCache` y los ajustes de Windows. La suite de GPU en serie dio 481 aprobadas, 37 omitidas y cero fallos. En una ejecución paralela anterior falló una prueba existente de write-watch que pasó al repetir en serie. Las pruebas DSP pasaron, incluida la de búferes solapados.

### 13.6 Reutilización de descriptores durante streaming

El usuario confirmó que en la pasada sin agrupación también hubo defectos, con menor incidencia. Su respuesta no distingue cuáles de los cuatro síntomas persistieron. El último resumen de esa pasada registró 146.502 ocasiones acumuladas en que se mantuvo la vista anterior mientras se esperaba otra. `HostHeap::mirror` permite mantener una vista colocada de la misma descripción en otra dirección (`Kin::Moved`) o una de otra resolución (`Kin::Sized`) con `VICTORY_KEEP_SHOWN=1`. La clasificación usa la descripción, formato y tamaño y puede conservar contenido de otro material. Esto ofrece una hipótesis concreta para colores incorrectos aun sin agrupar, pero el contador no localiza el suelo ni los coches. Una versión `diag` puede usar `same_bytes` y `VICTORY_POP_WATCH` en un intervalo corto para comparar vistas mantenidas con el contenido nuevo y guardar el fotograma anterior y posterior. La pasada diagnóstica debe mantenerse separada de la medición de FPS por el coste de leer fotogramas. Conservar las garantías de publicación tras los envíos previos y tras las cargas.

Para probar reutilización en `submitting`, no se propone reactivar `VICTORY_COHERENCE_GEN`: en `dist` PGO añadió 3,18 ms al sondeo y ahorró 1,98 ms en refrescos. El candidato es deduplicar solicitudes equivalentes antes de encolar trabajo en una tanda, reutilizando la identidad y los límites que la ruta ya calcula y partiendo la tanda cuando se interpone una escritura, remapeo o cambio de copia. La equivalencia requiere validar orden y contenido en replay y comparar el tiempo total de envío, incluidos los costes de deduplicar.

### 13.7 Reintentos con precarga temprana y presión de subida

El paquete `target/texture-memory-package` activó `VICTORY_PREWARM_INDIRECT_CLAMPS=1` y `VICTORY_COMPACT_SCRATCH=1`. En `target/texture-referencia-memoria-20261202-175320` los tres clamps se prepararon en una llamada de 9.270 ms que también inicia el dispositivo. Luego falló con `0x8007000E` al crear una lista para un preludio separado, antes del recorrido. La última muestra previa al fallo mostró 265 MiB de RAM física disponible y 941 MiB de margen comprometible. La cola de texturas informó 7.031 MB frente a su umbral de 6.296 MB. Se prepararon correctamente los clamps que antes fallaban bajo presión, pero el proceso agotó recursos en una reserva distinta.

En `target/texture-referencia-preludio-20261202-175617` se desactivó solo la grabación diferida de preludios mediante `VICTORY_SPLIT_PRELUDE=0`. La precarga volvió a completar los tres clamps. Antes del recorrido falló un búfer de subida de 1 GiB (`0x8007000E`) y después se retiró el dispositivo. La muestra previa registró 324 MiB de margen comprometible. Se produjeron avisos de fuentes de texturas de decoración que no pudieron actualizarse al suspender temporalmente las subidas. El código de esa ruta lee la vista disponible cuando la actualización falla. Esto confirma que la presión puede llegar a la generación de materiales, aunque el aviso no permite identificar qué objeto o color habría aparecido en pantalla.

`1a1daae` añade `VICTORY_COMPACT_SEND=1` en `host/send.rs`. El código normal redondea las reservas privadas de envío a potencias de dos. Bajo presión, el modo experimental busca reutilizar una reserva ya comprometida. Si no hay una del tamaño suficiente, devuelve las inactivas y redondea la nueva a 64 KiB. Conserva el contenido y la propiedad exclusiva de cada envío hasta completar su fence. El ejemplo unitario de 600 MiB más 12 bytes pasa de 1.024 MiB a 600 MiB más 64 KiB. El log del reintento anterior no identifica al llamador de la reserva de 1 GiB. Se agregó una traza explícita de tamaño solicitado y reservado en esta ruta para confirmarlo o descartarlo. En GPU pasaron 482 pruebas en serie, con 37 omitidas. Validar si abre el mismo guardado y medir fallos de reserva, margen de memoria y tiempo de carga antes de comparar imagen y FPS.

En `target/texture-referencia-envio-20261202-180346`, con agrupación y el mismo perfil de memoria del reintento anterior, la nueva ruta registró una solicitud de 801.462.448 bytes. Reservó 801.505.280 bytes (764,4 MiB), que son 259,6 MiB menos que los 1.024 MiB del redondeo anterior para esa solicitud. Avanzó más en la carga. Después fallaron un recurso UAV de 48 bytes (`0x8007000E`) y una reserva del proceso de 227.375 bytes. El mínimo muestreado fue de 563 MiB de memoria comprometible. La cadencia de muestreo no capturó el instante de las dos reservas fallidas.

El reintento `target/texture-referencia-un-worker-20261202-180600` añadió únicamente `VICTORY_PIPELINE_WORKERS=1` al mismo binario y perfil. Se observó otra reserva privada grande, esta vez de 1.057.357.824 bytes para una solicitud de 1.057.357.216. En una muestra de carga quedaron 177 pipelines en creación frente a 537 en la pasada anterior, en ventanas de carga distintas. El margen comprometible mínimo muestreado fue 687 MiB y quedaron 567 MiB de RAM física disponible en esa muestra. El proceso volvió a terminar antes de un recorrido comparable, con código `-1073740791` y sin un mensaje final que identifique la reserva responsable. La reducción de holgura es comprobable para cada solicitud. La estabilidad de la partida y el efecto en la imagen y los FPS quedan sin verificar. El binario operativo conserva la huella de `73997f4`.

### 13.8 Recuperación del guardado y control de la cola

La pasada `target/texture-card512-20261202-181015` redujo solo el límite de copias adicionales colocadas en VRAM de 1.581 MiB a 512 MiB. Llegó más lejos en la carga antes de fallar en reservas privadas de 43.384.832 y 8.388.608 bytes. La última muestra anterior al fallo tenía 63 MiB de margen comprometible y 333 MiB de RAM física disponible. El título informó de 98 % de carga de memoria y cero memoria comprometible en el reporte de cierre.

La restauración se comprobó otra vez en `target/texture-recovery-20261202-181259` con el binario exacto de `73997f4`, sin agrupación ni cambios de renderizado o de audio experimentales. También falló al reservar búferes de 4 MiB (`0x8007000E`), antes de perderse el dispositivo. El lanzador de prueba informó un desbordamiento de pila al drenar la salida del proceso. Así se reprodujo el problema de arranque con la misma compilación que anteriormente permitió jugar con el mando responsivo. Tras el cierre no quedaron procesos `victory.exe` ni `Foxhound.exe` y el sistema volvió a tener 19.029 MiB de RAM física disponibles.

Para recuperar el acceso al juego se probó el binario estable con `-LowMemory`, `VICTORY_RELAXED_ALIAS=0`, `VICTORY_LATE_WAIT_LISTS=24`, `VICTORY_KEEP_FREED=0` y `VICTORY_SPLIT_PRELUDE=0` en `target/texture-recovery-queue-20261202-181824`. La configuración mantiene el perfil Series S, DLSS Balanced, Frame Generation desactivado y los ajustes de entrada. La prueba puede afectar el ritmo de compilación y de envíos. El posible control adaptativo `VICTORY_PRESSURE_FLIGHTS=1` aplica límites de 64 listas con presión y 24 con margen inferior a 1,5 GiB, y usa el máximo habitual cuando se recupera. Las listas siguen retirándose por la ruta de fences existente. La versión instalada no incluye ese código.

La pasada de recuperación superó la carga y llegó a muestras de 4.771 a 9.814 dibujos por fotograma. Durante el tramo observado se anotaron 6,5 a 8,9 FPS en la mayoría de las muestras, con caídas puntuales. El log confirma que NVIDIA Reflex seguía activo. No se midió la latencia del mando. Se añadió `-Recovery` al lanzador PowerShell con los ajustes ensayados y se verificó la configuración efectiva en una ejecución que no inicia el juego. El modo de recuperación es optativo y la sesión de prueba sigue usando el ejecutable estable.

La sesión terminó con cierre normal de la ventana. En un tramo de escena de 59,30 s se registraron 400 fotogramas (6,75 FPS nativos), 395 por encima de 100 ms y un máximo de 932,3 ms. El modo permitió arrancar aunque el rendimiento quedó por debajo de las pasadas jugables anteriores. El control adaptativo queda como diseño pendiente de probar. No se incluyó en las modificaciones de esta ronda.

### 13.9 Coste del límite de envíos en el modo de recuperación

El usuario reportó menos FPS y peor respuesta del mando con la recuperación de 24 listas. La sesión jugable anterior con el mismo binario `73997f4` usaba el límite normal de 256 listas, agrupación indirecta, preludios separados y retención normal de buffers. Las últimas 45 ventanas de esa pasada dieron una espera media de 2,78 ms por fotograma debida al límite de listas en vuelo. En la recuperación con 24 listas fueron 66,61 ms. El modo mantuvo NVIDIA Reflex en Boost. La espera de envío es una medición de una etapa del motor. La latencia del mando a la pantalla sigue sin medirse.

Se repitió con el mismo ejecutable, perfil y caché, cambiando solo el límite a 64 (`target/texture-recovery-64-20261202-182256`). Ambas pasadas entraron en la escena y cerraron normalmente. Las ventanas abarcan el primer minuto a partir de la primera muestra de al menos 4.000 dibujos por fotograma. Los recorridos no están sincronizados.

| Límite de listas | Fotogramas / segundos completos | FPS nativos | Fotogramas >100 ms | Peor intervalo | Espera media por límite |
| --- | ---: | ---: | ---: | ---: | ---: |
| 24 | 405 / 59,27 s | 6,83 | 400 | 932,3 ms | 64,3 ms |
| 64 | 561 / 58,37 s | 9,61 | 340 | 487,8 ms | 35,0 ms |

El usuario confirmó que el mando se sintió más responsivo con 64 listas, aunque todavía por debajo de las sesiones anteriores. El lanzador usa ahora 64 listas cuando se elige `-Recovery`. El límite de 24 permanece disponible con `-Recovery -More @{VICTORY_LATE_WAIT_LISTS='24'}` para un arranque con presión más severa. El arranque normal y el binario quedan igual. La comparación mide una sesión por variante. Harán falta más repeticiones para estimar la estabilidad y la respuesta del mando fuera de esta escena.

Con 96 listas (`target/texture-recovery-96-20261202-182622`) se mantuvieron los demás ajustes. En una ventana de 59,86 s desde la primera muestra de al menos 4.000 dibujos por fotograma hubo 619 fotogramas (10,34 FPS), 255 por encima de 100 ms y un máximo de 1.627,1 ms. La misma ventana de diagnóstico atribuyó 1.523,1 ms de espera al límite de listas en ese pico. Una muestra independiente durante la partida dio 610 MiB de margen comprometible y 394 MiB de RAM física disponible. Se mantuvo 64 de forma predeterminada en la recuperación por el peor pico de 96 y el escaso margen registrado. Las escenas y los tiempos de carga difirieron entre sesiones.

### 13.10 Generaciones de descriptores y referencia elegida por el usuario

En la prueba con 96 listas el usuario volvió a observar parpadeo o texturas sin cargar. En una muestra del registro quedaron cero pipelines en creación, 543 entradas vencidas en la cola de texturas y una petición pendiente desde hacía 914 fotogramas. También se registraron 40.725 usos acumulados de textura neutra entre 50.000 publicaciones posteriores a la subida. Esos contadores pertenecen al heap entero y no señalan cuántas sustituciones fueron visibles. La compilación de pipelines no explica por sí sola los defectos de esa ventana.

`88fa254` corrige una condición de carrera en `descriptor/host.rs` y `draw.rs`. La cola preparaba la subida de una versión del descriptor y, al asociarle el trabajo asíncrono o la lista de comandos, volvía a pedir la versión actual del slot. Si el título había cambiado el descriptor entre esas dos lecturas, la espera podía quedar asociada a la versión nueva y al trabajo de subida anterior. Ahora la preparación conserva la generación con la que leyó la vista. La publicación mediante una lista, la cola de subida y los casos inmediatos asociados a la misma preparación descartan una generación que ya no coincide. La nueva prueba simula una reescritura y comprueba que solo se programa la generación correcta. La suite de GPU en serie pasó 483 pruebas durante la preparación del cambio. El resultado visual aún requiere validar en juego.

El usuario identificó el paquete anterior `target/indirect-depth-package` como una referencia más fluida, con pasajes que recuerda por encima de 13 FPS. Se verificó el SHA-256 `CC1B4F8F2B66718BDE3ED6B9F4BB41192F343BEB5B450FC3FF927D93B5C31A67` y se abrió en `target/depth-reference-repeat-20261202-183255` con Series S, DLSS Balanced, Frame Generation desactivado, Reflex Boost, agrupación activada, preludios separados, límite normal de 256 listas y `VICTORY_RELAXED_ALIAS=0`. Son los ajustes archivados de esa sesión. Para conservar el binario habitual intacto, la repetición ejecutó la copia archivada desde su ruta. Esa diferencia puede afectar la caché del controlador. La corrección de generaciones todavía queda fuera del binario de esta repetición.

La repetición cargó la escena. En 58,53 s de ventanas completas del primer minuto de carga gráfica se registraron 704 fotogramas (12,03 FPS nativos), 202 por encima de 100 ms y un máximo de 584,1 ms. Una muestra con 4.004 dibujos por fotograma dio 13,8 FPS. La pasada de recuperación de 64 listas había dado 9,61 FPS en su primer minuto de carga gráfica, con un recorrido distinto. Esta repetición recupera una referencia de rendimiento para el próximo ensayo de texturas. Aún queda verificar si la corrección conserva ese rendimiento y elimina los defectos observados.

El usuario confirmó más FPS y mejor respuesta del mando con el binario archivado. Persistieron parpadeos y unas pocas texturas sin cargar. La pasada llegó después a 14,8 FPS en una muestra con 4.141 dibujos por fotograma. La referencia para la próxima comparación será este binario con agrupación y preludios separados, aplicando únicamente la corrección de generaciones de descriptores a la variante. Mientras la partida seguía abierta, Windows informó unos 824 MB libres en C: y 49,3 GB en D:. El archivo de paginación existente tenía 14.204 MiB reservados y 500 MiB usados en la muestra. No se cambió su configuración. Se dejó continuar la sesión sin competir con una compilación.

### 13.11 Elección de la base y perfil RTX 4060 Laptop Optimized

El máximo promedio documentado en una pasada fue 15,42 FPS nativos, en `r5-ss-perf` (Ronda 5, commit `0f91055`, `dist` y PGO, Series S, DLSS Performance). En Balanced, Ronda 3 `a4d5b0f` llegó a 15,27 FPS en otra escena. Los archivos `settings.json` confirman los modos y sus huellas. Son referencias de corridas individuales. La escena estricta de la sección 11.5 da la comparación más repetible: la arquitectura de `a12e252`, incorporada al perfil de `4ba8d26`, promedió 14,99 FPS en tres pasadas Performance (máximo de pasada 15,28 FPS) y 14,83 FPS en Balanced frente a 13,53 de Ronda 5 en la misma escena. Comparar medias entre las diferentes escenas no aísla la compilación.

La rama `codex/rtx4060-stability` desciende de `4ba8d26` y conserva los ajustes arquitectónicos. Para fidelidad se parte de Series S con DLSS Balanced, Frame Generation desactivado y Reflex Boost, de la caché `D:\FoxhoundCache` y del PGO de arquitectura. El preset `-Profile 'RTX 4060 Laptop Optimized'` activa el perfil Series S y las reservas reducidas que se usaron en la última repetición jugable. Mantiene el agrupado indirecto, los preludios separados y el límite normal de listas. Usa `VICTORY_RELAXED_ALIAS=0`, como en la referencia interactiva. `-Recovery` conserva prioridad si se usa junto al preset. Se mantienen los modos DLSS, resolución y FPS explícitos del argumento correspondiente para los ensayos. La ruta habitual `dist` sigue siendo la misma.

La referencia de arquitectura archivada tiene SHA-256 `71715CCC68E3B92E5DFA2BA1384E60962B6D60B69BB1333B70A16002012ED66A`, el mismo del `settings.json` de `final-ss-bal-B`. La referencia interactiva reciente conserva la huella de la sección 13.10. La nueva compilación de la rama incorpora la corrección de orden UAV, DSP, generaciones de descriptor y coordinación de procesos. Las 483 pruebas de GPU pasaron en el árbol exacto de la compilación candidata. La compilación `dist` con PGO terminó y su huella quedó verificada como `2EB74DC7D3E619131990D18DC869C7F6CBB94771F94293F6130154603D366D27` en `target/fidelity-arch-package/victory.exe`. El ensayo de ese binario escribe en `target/fidelity-arch-live-20261202-184504`. La comparación entre el binario archivado y el candidato completo mide el conjunto de diferencias. Cualquier atribución a una modificación concreta requiere una comparación con una sola diferencia. Para la siguiente pasada mantener la misma caché, guardado y recorrido, comparar el periodo frío por separado y observar caras, teléfono, suelo y coches, junto a FPS nativos, p95/p99, picos, presión de memoria y respuesta del mando. Para comprobar los efectos que el perfil histórico omitía, usar variantes de un solo cambio tras estabilizar esta referencia.

El candidato superó la carga con el nuevo preset. En su primera ventana de escena, delimitada por el primer periodo con más de 4.000 dibujos por fotograma, se contaron 664 fotogramas en 59,20 s (11,22 FPS nativos), 223 por encima de 100 ms, ocho por encima de 200 ms y ninguno por encima de 400 ms. El mayor intervalo fue 300,9 ms. La referencia interactiva de la sección 13.10 dio 12,03 FPS y un máximo de 584,1 ms en su primera ventana. Son recorridos sin marcas sincronizadas. Se observa una diferencia de picos entre sesiones, con FPS inferiores en esta muestra del candidato. La fidelidad y la respuesta del mando requieren la confirmación del usuario. El binario operativo sigue siendo el anterior.

### 13.12 Prueba optativa con DLSS Frame Generation

`target/fidelity-framegen-live-20261202-185149` usó el mismo binario, Series S, DLSS Balanced, el perfil RTX 4060 Laptop Optimized y la misma caché que la sesión anterior. El único cambio en los ajustes efectivos archivados fue `VICTORY_FRAMEGEN=1`. Streamline cargó la función, confirmó la cadena de presentación y reportó estado `0x0` en la ventana medida, con un fotograma generado por presentación elegible. Se dejó la opción apagada por defecto en el perfil.

En 59,34 s de la primera ventana de escena (`23:52:50` a `23:53:50` UTC) se registraron 713 fotogramas nativos, 660 generados y 1.373 presentados. Los promedios respectivos fueron **12,02 FPS nativos**, **11,12 generados por segundo** y **23,14 FPS presentados**. En 53 presentaciones de la ventana Frame Generation estuvo inactivo. Ese modo se apaga en menús. El medidor del motor dio 88 intervalos por encima de 100 ms, cuatro por encima de 200 ms, dos por encima de 400 ms y un máximo de 649,7 ms. Las ventanas de la sesión sin FG y de esta sesión identifican carga gráfica por contador de dibujos, sin un recorrido sincronizado. Las cifras nativas y los picos no aíslan el coste de FG.

El usuario percibió una imagen más fluida y un ligero aumento del retardo del mando. La latencia entre la entrada y la pantalla no se midió. Frame Generation sigue como opción de prueba y la referencia para optimizar el rendimiento nativo mantiene FG apagado.
