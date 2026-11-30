# Foxhound Optimization Progress (RTX 4060 Laptop / i7-13620H)

Documento técnico persistente para continuar la optimización personalizada de Foxhound (`v0.8.2` base) sin repetir investigaciones ya realizadas.

## 1. Hardware y Entorno Objetivo

- **CPU**: Intel Core i7-13620H (Raptor Lake, 6 P-cores / 12 hilos + 4 E-cores / 4 hilos = 16 hilos lógicos; AVX2, FMA, BMI2, SSE4.2, SHA, VAES, GFNI).
- **GPU**: NVIDIA GeForce RTX 4060 Laptop GPU (Ada Lovelace, 8188 MiB GDDR6 VRAM, driver 610.88 / 32.0.16.1088, Wave32 nativo).
- **RAM**: 32 GB DDR4 (31.63 GiB visibles, `limited_host_ram() == true`).
- **Discos (estado al retomar 2026-11-30 17:57)**:
  - `C:`: **450.53 GB usados / 0.79 GB libres** (CRÍTICO: `%LOCALAPPDATA%\victory\cache` ocupa **4,397.22 MB** en `C:` y bloquea crecimiento del pagefile).
  - `D:`: **869.75 GB usados / 61.75 GB libres** (`<REPO_ROOT>` y dump del título en `<YOUR_GAME_DIR>`).
- **Toolchain**: `rustc 1.98.1` / `cargo 1.98.1` (`x86_64-pc-windows-msvc`), VS 2022 Build Tools, .NET Framework `csc.exe` para `Foxhound.exe`.
- **Streamline / DLSS SDK**: Presente en `%LOCALAPPDATA%\victory\nvidia-sdk\Streamline\bin\x64`.

## 2. Estado recuperado de OpenAI Codex

- **Rama actual**: `rtx4060-laptop`, basada en `v0.8.2` (`7281175`).
- **Commits realizados por Codex** (ningún cambio al código Rust del motor aún):
  1. `7d9c6df` — `Capture reproducible FoxHound benchmark runs with the original engine` (`docs/rtx4060-benchmark.md`, `scripts/play-foxhound.ps1`).
  2. `6b3bd3a` — `Enable frame telemetry for benchmarks even when the shell filters info` (`scripts/play-foxhound.ps1`: fuerza `VICTORY_LOG=info`).
  3. `2c4a8cb` — `Summarize complete frame windows between gameplay markers` (`scripts/summarize-run.ps1`).
- **Binario base compilado**: `target\dist\dist\victory.exe` y paquete `target\foxhound-windows-x64` (SHA-256 `AA0AE2A0F1F01C2F5DE2FCEE304C7D38E12048804B034358AF5A1CD1A70C3E3E`, perfil `dist`: `lto = "fat"`, `codegen-units = 1`, `-C target-cpu=x86-64-v3`).

## 3. Referencias de Rendimiento Base (Capturas de Codex en `%LOCALAPPDATA%\victory\logs`)

Todas las corridas usaron `build=dist`, `console=series-x`, `res=1440`, `VICTORY_FRAME_INTERVAL_MS=16.667` (objetivo 60 FPS), FG desactivado:

| Corrida | Configuración clave | Ventana | FPS nativos | Media / Mediana ms | Longest ms | Hallazgos clave |
|---|---|---|---|---|---|---|
| `base-01` | DLSS off | N/A (sin `info` log) | ~1–5 FPS en carga (`window.csv`) | ~210–380 ms | 895.5 ms | `WARN host memory pressure`: `physical_free_mib=1978`, `available_commit_mib=4007`. |
| `imagen-dlss` | DLSS Balanced (`1484x835` → `2560x1440`) | 90.01 s (588 frames) | **6.53 FPS** | 153.1 ms / ~105–150 ms | 675.8 ms | 452/588 frames >100 ms; `pipelineWarmup: active`; submitting thread 108.2 ms (29.5 ms GPU stall por `BEHIND_PLACED`); VRAM reservada fantasma 1636 MB. |
| `repeticion-02` | DLSS Balanced | 49.69 s (315 frames) | **6.34 FPS** | 157.7 ms / ~152 ms | 542.3 ms | **CRASH `LLVM ERROR: out of memory` / `Buffer allocation failed`**. Submitting 129.7 ms (35.9 ms GPU stall por `BEHIND_PLACED`); 10 workers de pipelines simultáneos. |
| `workers4-03` | DLSS Balanced + `VICTORY_PIPELINE_WORKERS=4` | ~75 s (`run.log`) | ~7–8 FPS | ~130–152 ms | 537.0 ms | No crasheó, pero `workers4-03-memory.csv` mostró `availableMiB` cayendo a **462 MiB** y `commitFreeMiB` a **60 MiB**. Submitting 120.4 ms (**60.8 ms GPU stall** por `BEHIND_PLACED`). |

## 4. Cuellos de Botella Verificados (Código + Telemetría Real)

### A. Crisis de Disco `C:` (0.79 GB libres) y Agotamiento de Commit (60 MiB libres → LLVM OOM)
- `%LOCALAPPDATA%\victory\cache` ocupa **4.40 GB en `C:`** (`shaders` 2.10 GB, `pipelines` 1.36 GB, `images` 0.94 GB).
- Con `C:` a 0.79 GB libres, el pagefile de Windows no puede crecer más allá de ~48.2 GB virtuales totales, y `crates/victory-gpu/src/pipeline/make.rs` lanza por defecto `(16 * 3 / 4).clamp(2, 8) = 8` + `2` screen = **10 hilos compiladores LLVM/NVIDIA simultáneos** sin verificar `residency::pressured()` ni `residency::critical_commit()`.
- **Solución**:
  1. Configurar caché en `D:` (`VICTORY_CACHE_DIR` / `victory.toml` / `scripts/play-foxhound.ps1` / `Launcher.cs`) y migrar caché existente fuera de `C:`.
  2. En `crates/victory-gpu/src/pipeline/make.rs`: limitar workers por defecto en sistemas `limited_host_ram` (o cuando hay E-cores), pausar compilación temprana (`early`/`slow`) bajo `residency::pressured()` o `critical_commit()`, y confinar workers de fondo (`victory-pipelines-*`, `dstorage`) a E-cores.

### B. Bloqueo Síncrono de GPU de 29.4–60.7 ms/frame (`BEHIND_PLACED` en `card_steps.rs`)
- En las 3 corridas con telemetría, el 100 % del `waiting for flights` en el submitting thread provino de `BEHIND_PLACED` (`0.29`–`0.75` envíos rechazados/frame → `settle` completo):
  - `imagen-dlss`: **29.4 ms/frame** (de 108.2 ms)
  - `repeticion-02`: **35.6 ms/frame** (de 129.7 ms)
  - `workers4-03`: **60.7 ms/frame** (de 120.4 ms)
- En `crates/victory-gpu/src/host/card_steps.rs` ya existen `VICTORY_PLACED_ORDER=1` (`cut_for`) y `VICTORY_PLACED_READS=1` (`read_behind_placed` + guardia `placed_read_on_cpu`), pero están **apagados por defecto** y no activados en `play-foxhound.ps1` ni `Launcher.cs`.
- Además, `card_steps` planning tomó **4.9–16.8 ms/frame** porque `mapped()` llama `read_into` (verificación por página) y `holder()` hace búsqueda lineal en `writers` para miles de fills.

### C. Bug de Reserva Fantasma de VRAM en `targets_room_kept()` (`crates/victory-gpu/src/resource.rs:1986-2047`)
- En la RTX 4060 Laptop (presupuesto DXGI ~6,832–6,918 MB), `Series X` reserva `most = 3,072 MB` para render targets y solo libera la reserva si `targets >= most / 2` (`1,536 MB`) y sin crecimiento por 20 s.
- Con DLSS Balanced (`1484x835`), los render targets se estabilizan en **1,436–1,526 MB** (justo por debajo de 1,536 MB).
- Resultado: **1,546–1,636 MB de VRAM quedan permanentemente bloqueados como reserva fantasma** mientras el uso real es solo 5,618–5,857 MB → `"no room, new textures wait"` todo el juego, 34,000+ re-chequeos de texturas y >1 GB de GDDR6 desaprovechada.

### D. Contención Híbrida P-cores vs E-cores en i7-13620H (6P+4E / 16T) y Sobrecarga CPU
- `crates/victory-gpu/src/cores.rs` solo tiene `keep_on_fast_cores` (P-cores), pero NO tiene `keep_on_slow_cores` (E-cores) para hilos de fondo (compiladores de pipelines, descompresión `dstorage` de 16 hilos, librerías en disco).
- Con `VICTORY_DSTORAGE_WORKERS` por defecto = 16 hilos + 10 pipeline workers + 8 `VICTORY_THIN` + 4 `VICTORY_LAND` + helpers + hilos del título, los 6 P-cores se saturan (CPU total >600 ms/frame repartidos en 10 núcleos físicos de portátil), alargando `VICTORY_THIN` a **339–493 ms/frame** y `preparing` (sin waits) a **60–94 ms/frame**.

### E. Latencia de Entrada (NVIDIA Reflex desconectado sin Frame Generation)
- `crates/victory-gpu/src/streamline.rs` solo carga y activa `FEATURE_REFLEX` / `FEATURE_PCL` cuando `plan.framegen == true`.
- En Ada Lovelace (RTX 4060), activar **NVIDIA Reflex Low Latency (+ Boost)** independientemente de Frame Generation (con `VICTORY_REFLEX=1` / `boost` + `slReflexSleep` y marcadores PCL) reduce la cola CPU→GPU y el input lag en renderizado nativo / DLSS SR.

### F. Compilación Específica de Microarquitectura (Raptor Lake)
- `scripts/build-launcher.ps1` compila con `-C target-cpu=x86-64-v3`.
- En i7-13620H, `-C target-cpu=raptorlake` (o `native`) habilita scheduling exacto de Raptor Lake + AVX2/FMA/BMI2/ADX/SHA/VAES/GFNI/MOVBE sin penalizaciones genéricas.

## 5. Plan Incremental de Optimizaciones

| Fase | Cambio | Impacto esperado | Riesgo | Estado |
|---|---|---|---|---|
| 1 | Caché migrada de `C:` (4.40 GB, 56,554 archivos) a `D:\FoxhoundCache` + `victory.toml` local + soporte `VICTORY_CACHE_DIR` en `play-foxhound.ps1` y `Launcher.cs` | Libera 4.40 GB en `C:` (`0.79 GB` → `5.20 GB` libres), desbloquea pagefile | Muy bajo | **Completado** |
| 2 | `cores.rs` + `pipeline/make.rs` (`1f6406c`): afinidad E-cores (`keep_on_slow_cores`), pausa de pipelines `early`/`slow` bajo `critical_commit`, 4 workers por defecto en portátil híbrido 32 GB (`6P+4E`) | Elimina `LLVM ERROR: out of memory` y retira compilación de shaders de los 6 P-cores | Bajo | **Completado** |
| 3 | `resource.rs` (`e592c8a`): `targets_reserve_mb` ajustada por modo DLSS (`2048 MB` Balanced, `1536 MB` Performance, `2560 MB` Quality) | Libera ~1.55–1.64 GB de VRAM bloqueados permanentemente por reserva fantasma en 8 GB GPU | Bajo | **Completado** |
| 4 | `card_steps.rs` + `descriptor.rs` (`a6b7c88`) + `play-foxhound.ps1`/`Launcher.cs` (`3ae4d3b`): `WriterIndex` `O(log W + K)`, batching de `Slots::write` vía `constant_slots` (~15k locks/frame menos) y activación de `VICTORY_PLACED_ORDER=1` + `VICTORY_PLACED_READS=1` | Elimina stalls síncronos de GPU de 29.4–60.7 ms/frame (`BEHIND_PLACED`) y acelera planificación/envío | Medio (requiere verificación visual y de FPS en partida) | **Completado (pendiente medición en juego)** |
| 5 | `streamline.rs` + `abi.rs` (`3ae4d3b`): NVIDIA Reflex Low Latency + Boost independiente de Frame Generation (`VICTORY_REFLEX=boost`, `slReflexSleep` + marcadores PCL) | Reduce cola CPU→GPU y latencia de entrada en nativo / DLSS SR sin FG | Bajo | **Completado y validado en RTX 4060** |
| 6 | `scripts/build-launcher.ps1` (`3ae4d3b`): compilación personalizada `dist` para Intel Raptor Lake (`-C target-cpu=native`, `lto = "fat"`, `codegen-units = 1`, `CFLAGS=/arch:AVX2` para `mimalloc`) | Habilita scheduling Raptor Lake + AVX2/FMA/BMI2/ADX/SHA/VAES/GFNI/AVX-VNNI | Muy bajo | **Completado** |
| 7 | Benchmark real en partida (comparativa A/B contra `imagen-dlss` y `workers4-03`), captura `-Build diag` para perfilado profundo de los siguientes cuellos de botella y PGO opcional tras estabilizar cambios | Medición verificada de FPS nativos, frame times y memoria commit/VRAM | N/A | **Siguiente paso** |

## 6. Registro de Cambios, Compilación y Verificaciones (2026-11-30)

### Commits en rama `rtx4060-laptop` (sobre `2c4a8cb`)
1. `1f6406c` — `Keep background pipeline compilers on E-cores and guard against commit OOM`
   - Archivos: `crates/victory-gpu/src/cores.rs`, `crates/victory-gpu/src/pipeline/make.rs`
2. `e592c8a` — `Scale render-target VRAM reserve with DLSS mode on 8 GB GPUs`
   - Archivos: `crates/victory-gpu/src/resource.rs`
3. `a6b7c88` — `Index card_steps writers in O(log W) and batch Slots::write CBV updates`
   - Archivos: `crates/victory-gpu/src/host/card_steps.rs`, `crates/victory-gpu/src/descriptor.rs`, `crates/victory-gpu/src/descriptor/host.rs`
4. `3ae4d3b` — `Enable standalone NVIDIA Reflex Boost, placed card steps, and Raptor Lake native dist build`
   - Archivos: `crates/victory-gpu/src/streamline/abi.rs`, `crates/victory-gpu/src/streamline.rs`, `scripts/play-foxhound.ps1`, `scripts/build-launcher.ps1`, `launcher/Launcher.cs`
- Configuración local (git-ignored): `victory.toml` (`game_dir = '<YOUR_GAME_DIR>'`, `cache_dir = 'D:\FoxhoundCache'`).
- Caché migrada y verificada bit a bit (`robocopy /E /MT:8`): **56,554 archivos / 4,397.22 MB** movidos de `%LOCALAPPDATA%\victory\cache` a `D:\FoxhoundCache`. Espacio libre en `C:` subió de **0.79 GB → 5.20 GB** (`D:` mantiene **55.52 GB** libres).

### Resultados de Pruebas y Compilación
- `cargo xtask policy`: **OK** (`asset policy: 292 files ok`).
- `cargo clippy -p victory-gpu -- -D warnings`: **OK** (0 warnings, 0 errors).
- Tests unitarios ejecutados y aprobados: **64 passed, 0 failed** (`cores`: 1, `pipeline::make`: 8, `resource::tests`: 20, `host::card_steps`: 15, `streamline`: 20) + `victory-core`: 13 passed.
- Compilación paquete personalizado (`powershell -ExecutionPolicy Bypass -File .\scripts\build-launcher.ps1 -Package`, 3m 49s):
  - `target\foxhound-windows-x64\victory.exe`: 10,974,720 bytes, SHA-256 `7EDD59E45D87C565472584C3DC1E23EA2A6AAA470037267E520E3BEF5A273D17`
  - `target\foxhound-windows-x64\Foxhound.exe`: 95,744 bytes, SHA-256 `3721E00977E182CCFDC21CA4DEC1110BBAF09457CC1DED0B86A7A6B19B969C17`
  - `target\foxhound-windows-x64.zip`: 4,543,873 bytes, SHA-256 `675F905CBB3F04F0712CE88934D7C528210034881BF407F49B8428031ED33B7A`
- Validación en hardware real (`victory.exe upscaler-check --device` con `VICTORY_REFLEX=boost`, `VICTORY_STREAMLINE_PRESENT=1`):
  - `adapter="NVIDIA GeForce RTX 4060 Laptop GPU"`, `own_memory_mb=7956`, `host wave lanes min=32 max=32`.
  - `fast=12 of=16` confirmado por `GetSystemCpuSetInformation` (12 hilos P-core + 4 hilos E-core).
  - `Streamline: DLSS Super Resolution loaded streamline=2.14.16 ngx=310.9.16`.
  - `Streamline: standalone NVIDIA Reflex enabled (VICTORY_REFLEX=off|on|boost) code=0 mode=2 sleep=true result="ok"`.
  - DLSS ejecutado 3 veces en GPU sin errores y `Streamline shut down: ok (0)`.

### Optimizaciones Descartadas y Motivos
- **`panic = "abort"` en perfil `dist`**: Descartado; `victory-gpu` utiliza `std::panic::catch_unwind` explícitamente en `list/thin.rs` y `watch.rs` para aislar fallos de hilos trabajadores.
- **PGO antes de estabilizar el código**: Pospuesto hasta completar la primera ronda de benchmarks en juego y cualquier optimización adicional en `watch.rs` / `host.rs` / `list/thin.rs`, ya que cada cambio significativo en hot paths invalida el perfil `.profdata`.
- **Reescribir la comparación de páginas de descriptores (`descriptor.rs`)**: Descartado por ahora; `VICTORY_SYNC_IN_PLACE=1` + `VICTORY_HEAP_SYNC_AT_SUBMIT=1` ya ejecuta en paralelo con `safecopy` AVX2 y el hilo de envío solo esperó `0.20–0.42 ms/frame` por ello en los logs base.

### Próximos Pasos Pendientes
1. **Medición real en partida (mismo guardado y recorrido de 60–90 s que `imagen-dlss` y `workers4-03`)**:
   ```powershell
   $juego = '<YOUR_GAME_DIR>\game_scarlett_master.exe'
   powershell -ExecutionPolicy Bypass -File .\scripts\play-foxhound.ps1 -Exe $juego -Build dist -Res 1440 -Dlss balanced -More @{ VICTORY_FRAME_INTERVAL_MS = '16.667' } -BenchmarkName opt-r1-balanced
   ```
   Verificar en `run.log`:
   - Que `submissions refused for the card's steps` (`BEHIND_PLACED`) baje de `0.29–0.75/frame` (29.4–60.7 ms/frame de stall) hacia `~0`.
   - Que `the texture queue's room` libere los ~1,546–1,636 MB de reserva fantasma de render targets tras 20 s.
   - Que `pipeline workers` muestre `workers=4` en E-cores y no ocurra `LLVM ERROR: out of memory`.
   - Comparar FPS nativos y `meanFrameMs`/`p95`/`p99` con `.\scripts\summarize-run.ps1`.
2. **Evaluar también perfil `Series S` (`-SeriesS -Dlss balanced` / `performance`)** en 8 GB VRAM para comparar techo de FPS nativos sin saturación de VRAM.
3. **Captura `-Build diag` (`-TraceAfterSeconds 90`)** tras esta ronda para perfilar los siguientes mayores consumidores de CPU (`asking the write watch` 11.5–19.6 ms, `lists' steps` / `refreshes` 32–37 ms, `VICTORY_THIN` 339–493 ms totales en 8 hilos).
4. **PGO (Profile-Guided Optimization)** una vez cerrada la segunda ronda de optimizaciones de CPU/GPU.

