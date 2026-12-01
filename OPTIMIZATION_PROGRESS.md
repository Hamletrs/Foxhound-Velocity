# Foxhound Optimization Progress (RTX 4060 Laptop / i7-13620H)

Documento técnico persistente para continuar la optimización personalizada de Foxhound (`v0.8.2` base) sin repetir investigaciones ya realizadas.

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

## 5. Estado de Verificación y Binario Final Empaquetado

- **`cargo xtask policy`**: `292 files ok`.
- **`cargo clippy -p victory-gpu -- -D warnings`** y **`cargo clippy -p victory-hle -- -D warnings`**: **0 warnings, 0 errors**.
- **Tests unitarios (`cargo test -p victory-gpu --lib`)**: **474 passed, 0 failed** (incluyendo nuevos tests para `placed_read_on_cpu_checks_only_steps_behind_placed`, `default_window_card_mb` en WDDM 8 GB, `default_card_limits_mb`, `WriterIndex`, `targets_reserve_mb`, `cores`, `streamline`).
- **Paquete final PGO + Raptor Lake native** (`target\foxhound-windows-x64`):
  - `victory.exe`: `13,550,592` bytes, SHA-256 `7841A7EE17C0D40CA69EB790B5BFFFE1BF727F707F9C746E4AB76E14028E1DE2`
  - `Foxhound.exe`: `95,744` bytes, SHA-256 `B71FA1F19FD6A360C35DA788FF6D907C431EA655DD6CDC9DDD831B2AD7CAC20B`
  - `foxhound-windows-x64.zip`: `5,592,832` bytes, SHA-256 `9AFDB8AB07711639E5F8CE59D34AD436DED02DE8F4177D00563EBAC62882802E`
  - Perfil PGO persistido (git-ignored) en `target\pgo-data\merged.profdata` (`5,207,064` bytes, 14,979 funciones, 66.6 mil millones de conteos reales).
- **Estabilidad**: **0 crashes OOM** y **0 errores fatales (`ERROR` / `device removed`)** en 14 corridas consecutivas.

## 6. Evaluación de Memoria Virtual y Unidad `C:`

- Con la caché migrada a `D:\FoxhoundCache`, `C:` dispone de **5.47 GB libres** (suficiente para evitar el `LLVM ERROR: out of memory` en todas las pruebas realizadas).
- **Matiz importante**: en **Series X 1440p**, el commit libre del sistema sigue bajando hasta **281–418 MiB** en momentos de carga máxima (margen ajustado si hay navegadores u otras apps pesadas abiertas simultáneamente). En **Series S**, el commit libre se mantiene sobrado en **4,250–4,653 MiB**.
- **No se ha modificado ninguna configuración de Windows**. Si el usuario desea ampliar el margen de seguridad para sesiones largas en Series X, puede opcionalmente mover o añadir un archivo de paginación (pagefile) en `D:` (54 GB libres) desde la configuración de Windows.

## 7. Optimizaciones Descartadas y Motivos

- **`panic = "abort"` en `dist`**: Incompatible con `std::panic::catch_unwind` en `list/thin.rs` y `watch.rs`.
- **`VICTORY_WINDOWS_BAR_MB=1536`** (`ab-barwin-1536`): `12.04 FPS` vs `12.61 FPS` de ventanas de dos lados (`CARD_WINDOWS_MB=1024`) por escrituras CPU más lentas sobre BAR WC.
- **Reducir presupuesto de texturas a 1,800 MB para meter todas las ventanas en VRAM** (`ab-all-vram-geom`): `12.13 FPS` vs `12.61 FPS`; aumentó thrashing de texturas y `lists' steps` a 30.6 ms.
- **Desactivar `VICTORY_PASSES_HOT=0` / bajar `FAST_CORES=1` / `WIDE_THREADS=4`** (`ab-cpu-tuning`): `11.39 FPS` (-1.22 FPS / -9.7 %); los defaults de Foxhound rinden mejor en los 6 P-cores del i7-13620H.
- **Eliminar `barrier_groups`** (`diag-bar-groups`, `VICTORY_BARRIER_TEST=groups`): Sin ganancia medible en GPU Ada Lovelace (~71.5 ms GPU activa).
- **Reescribir comparación de páginas de descriptores (`descriptor.rs`)**: Ya usa `safecopy` AVX2 en paralelo y el hilo de envío espera solo `0.2–1.2 ms/frame`.
- **Volcado PGO con `%c` continuo o UCRT `exit(0)`**: `%c` produce `.profraw` truncado en MSVC y `exit(0)` dispara Breakpad en destructores C++ del título; resuelto limpiamente llamando a `__llvm_profile_write_file()` detrás de `--features pgo-gen`.

## 8. Próximos Pasos Recomendados (Opcional / Siguiente Fase)

1. **Prueba interactiva en partida con control del jugador**: Verificar visualmente fluidez, latencia con Reflex Boost, ausencia de artefactos en personajes/texturas y comparar experiencia real entre **Series X 1440p DLSS Balanced (~13.2 FPS nativos)** y **Series S DLSS Balanced (~15.3 FPS nativos, 4.3 GB commit libre)**.
2. **Siguiente cuello de botella CPU en Series S (hacia 18–20+ FPS nativos)** según el perfil PGO de 66.6 mil millones de ejecuciones:
   - `victory_gpu::texture::digest` (#1 más caliente: 2.55 mil millones de conteos) → evaluar aceleración SIMD AVX2/AES-NI/BLAKE3 o reducción de re-hashing de texturas sin cambios.
   - `victory_formats::bcpack` (#5/#14/#15: 1.35 mil millones de conteos) y decodificación de audio `victory_hle::dsp` / `victory_formats::xma` (#2/#3/#4: 3.5 mil millones de conteos) → vectorización AVX2 / afinidad a E-cores para hilos de audio/descompresión si no compiten con el frame.
   - `VICTORY_THIN` (`215–265 ms` totales en 8 hilos) y `VICTORY_INDIRECT_MERGE` / optimización de `4,188` ejecuciones indirectas por frame (principal coste GPU restante: `32.1 ms` en `indirect`).
3. **Evaluar DLSS Performance / Frame Generation como complemento**: Con la base nativa ya duplicada (**6.53 → 13.2–15.3 FPS**) y Reflex Boost activo, probar DLSS Performance (nativo) o Frame Generation opcional tras validar la estabilidad visual en partida.
