<p align="center">
  <img src="branding/foxhound-velocity-banner.png" alt="Foxhound Velocity — Performance. Precision. Stability." width="100%" />
</p>

<p align="center">
  <img src="branding/foxhound-velocity-horizontal.svg" alt="Foxhound Velocity Logo" width="520" />
</p>

<p align="center">
  <strong>Performance. Precision. Stability.</strong><br/>
  <em>Fork de Foxhound enfocado en rendimiento, precisión gráfica, estabilidad de frame pacing y eficiencia de hardware.</em>
</p>

<p align="center">
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/releases/latest"><img src="https://img.shields.io/github/v/release/Hamletrs/Foxhound-Velocity?include_prereleases&style=for-the-badge&color=00A8FF&label=Release" alt="Última versión" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/Hamletrs/Foxhound-Velocity?style=for-the-badge&color=2563EB&label=License" alt="Licencia" /></a>
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/Hamletrs/Foxhound-Velocity/ci.yml?branch=codex%2Frtx4060-stability&style=for-the-badge&label=CI" alt="Estado CI" /></a>
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/releases"><img src="https://img.shields.io/github/downloads/Hamletrs/Foxhound-Velocity/total?style=for-the-badge&color=00A8FF&label=Downloads" alt="Descargas" /></a>
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/stargazers"><img src="https://img.shields.io/github/stars/Hamletrs/Foxhound-Velocity?style=for-the-badge&color=2563EB&label=Stars" alt="Estrellas" /></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-0B0F14?style=for-the-badge&labelColor=111822&color=00A8FF" alt="Plataforma Windows x64" />
</p>

<p align="center">
  <a href="https://github.com/Hamletrs/Foxhound-Velocity/releases/latest"><strong>⬇ Descargar última Experimental Preview (v0.1.0 — Windows x64)</strong></a>
  &nbsp;&nbsp;|&nbsp;&nbsp;
  <a href="README.md">English</a> · <strong>Español</strong>
</p>

---

### Resumen rápido

| Aspecto | Resumen |
|---|---|
| **Identidad** | Proyecto independiente basado en [readmet3xt-lab/foxhound](https://github.com/readmet3xt-lab/foxhound) (`v0.8.2`, originado en [Marvisak/VIctory](https://github.com/Marvisak/VIctory)), especializado inicialmente en **NVIDIA Ada Lovelace** e **Intel Raptor Lake**, con compilación portátil `x86-64-v3`. |
| **Estado** | **Experimental Preview (`v0.1.0`)** — en desarrollo activo hacia metas nativas de 20 / 25 / 30 FPS; aún no alcanza 30 FPS estables en escenas densas y conserva defectos visuales puntuales. |
| **Hardware probado** | **NVIDIA GeForce RTX 4060 Laptop GPU (8 GB GDDR6)** + **Intel Core i7-13620H** (32 GB DDR4, Windows 11 x64). |
| **Rendimiento** | Pruebas históricas de Rondas 3–5 y prototipos P0–P3 midieron **+102 % FPS nativos** en Series X (`6.53 -> 13.19 FPS`) y **+12.34 % (`13.34 -> 14.99 FPS`)** en Series S DLSS Performance A/B; DLSS Frame Generation opcional alcanzó **23.14 FPS presentados** (`12.02` nativos). |
| **Rama principal** | `codex/rtx4060-stability` (las 5 ramas públicas compilan sin archivos propietarios; requiere `VICTORY_BCPACK_TABLES` externo en ejecución para texturas BCPack). |

> **Aviso de obra derivada modificada (GNU GPLv3 §5):**  
> Este repositorio es una versión modificada de `readmet3xt-lab/foxhound` (`v0.8.2`), actualizada hasta diciembre de 2026 bajo la identidad **Foxhound Velocity**. Conforme a la licencia **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**, todo el código modificado se distribuye bajo `GPL-3.0-or-later` (ver [LICENSE](LICENSE)).

> **Política de activos y aviso legal — Sin archivos propietarios:**  
> **Este repositorio y sus releases no incluyen archivos del juego, ejecutables, shaders extraídos, texturas, audio, claves, tablas BCPack ni capturas.** Debes aportar tu propia copia legal del título (`game_scarlett_master.exe` Xbox Series `v1.0.2.1`), las tablas BCPack externas (`VICTORY_BCPACK_TABLES`) y opcionalmente el SDK Streamline de NVIDIA fuera del repositorio. Ver [docs/asset-policy.md](docs/asset-policy.md).

---

## Principales optimizaciones implementadas

- **GPU (`victory-gpu`, `victory-shader`):**
  - `VICTORY_BINDLESS_ROOT_SRVS=1`: Root SRVs en `ResourceDescriptorHeap` conservando el 100 % de comprobación de límites (`291/291` pruebas en verde, 0 TDR).
  - `VICTORY_INDIRECT_DATA_MERGE=1`: Agrupado multi-registro de `ExecuteIndirect` (**-69.4 %** llamadas: `4,502 -> 1,379` cmds/frame).
  - `VICTORY_SMART_BARRIERS=1`: Filtrado inteligente de barreras mejoradas (**-74.2 %** barreras UAV globales redundantes: `840 -> 216`/frame).
  - `VICTORY_RELAXED_ALIAS=1`: Casting cero-copias `ID3D12Device10` (`R32_UINT <-> R9G9B9E5_SHAREDEXP`), desactivado por defecto en el perfil `RTX 4060 Laptop Optimized` para priorizar estabilidad.
- **CPU, Audio DSP y Estabilidad:**
  - `VICTORY_SPLIT_PRELUDE=1` y `VICTORY_GUARD_FIRST=1` (`VICTORY_GUARD_HOT=0`): Grabación de preludios en `victory-send` e hilo `victory-guard` en P-cores.
  - Hashing **VAES + AVX2** en `texture::digest` con despacho dinámico por CPUID (`-80.5 %` conteos PGO).
  - `AskCache`, `BoundRootCache` y `card_steps` `O(log W)` (0 rechazos `PLACED_READER` y 0 fallbacks `ask_more`).
  - Publicación diferida de texturas ligada a la generación exacta del descriptor (`52e219e`).
  - Vectorización AVX2+FMA en FFT de convolución DSP y soporte seguro de buffers solapados (`2d7586a`).
  - Carga externa de tablas BCPack vía `VICTORY_BCPACK_TABLES`, preservada en `Foxhound.exe` y `scripts/play-foxhound.ps1`.

---

## Comparativas reales de rendimiento

> **Distinción obligatoria:**  
> - **FPS nativos vs. Frame Generation:** Todos los benchmarks siguientes muestran **FPS nativos con Frame Generation DESACTIVADO**, salvo donde se indica explícitamente `FPS presentados` con FG ON.  
> - **Benchmarks históricos vs. compilación actual:** Las cifras de Rondas 1–5 y `rtx4060-arch-exp` son mediciones históricas en compilaciones experimentales `target-cpu=native` y **no** representan rendimiento garantizado para la preview portátil `v0.1.0`.

| Referencia / Perfil | Variante | FPS nativos | Media ms | p95 ms | Notas |
|---|---|---:|---:|---:|---|
| Stock `v0.8.2` (`imagen-dlss`, Series X 1440p DLSS Bal) | Base Codex | **6.53** | 153.10 | — | Warmup activo, 1,636 MB reserva fantasma |
| Ronda 3 + PGO (Series X 1440p DLSS Bal, prom. 2 corridas) | Histórico | **13.19** | 75.80 | — | **+102 %** sobre stock `v0.8.2` |
| Series S DLSS Perf (prom. 3 pares A/B, escena pesada) | Ronda 5 → Arch (`B`) | 13.34 → **14.99** | 74.96 → **66.73** | 99.3 → **96.4** | **+12.34 %**, submitting `65.04 -> 56.75 ms` |
| Series S DLSS Bal (A/B, escena pesada) | Ronda 5 → Arch (`B`) | 13.53 → **14.83** | 73.94 → **67.43** | 101.8 → **92.9** | **+9.6 %**, `>100 ms` **-51.6 %** |
| Base jugable restaurada (`2d7586a` / local `73997f4`) | Series S DLSS Bal | **12.03–14.8** | — | — | Depende de la densidad de escena |
| Candidato recomendado (`52e219e` / local `88fa254`) | `RTX 4060 Laptop Optimized` | **11.22** | — | — | Ventana inicial `>4,000` draws (máx. `300.9 ms`) |
| DLSS Frame Generation opt-in (`c24c183`, `VICTORY_FRAMEGEN=1`) | Series S DLSS Bal | **12.02** nativos | — | — | **23.14 FPS presentados** (`660` frames generados) |
| **`v0.1.0 — Experimental Preview` (portátil `x86-64-v3`)** | Validación arranque/menú | **33.3 ms** pacing | — | — | Arranque limpio, `83,846` PSOs, `0` errores/OOM |

---

## Requisitos e instalación

1. Descarga **`foxhound-windows-x64.zip`** desde [**Releases**](https://github.com/Hamletrs/Foxhound-Velocity/releases/latest), verifica el SHA-256 y extrae `Foxhound.exe`, `victory.exe`, `LICENSE` y `README.txt` juntos.
2. Mantén tu copia legal del título (`game_scarlett_master.exe` `v1.0.2.1`) fuera del repositorio.
3. Configura `VICTORY_BCPACK_TABLES` apuntando a tu archivo externo `bcpack-tables.bin`:
   ```powershell
   [Environment]::SetEnvironmentVariable('VICTORY_BCPACK_TABLES', 'C:\ruta\a\bcpack-tables.bin', 'User')
   ```
4. *(Opcional)* Descarga `streamline-sdk-v2.14.16.zip` desde [NVIDIA-RTX/Streamline](https://github.com/NVIDIA-RTX/Streamline/releases), extráelo externamente y selecciona su carpeta `bin\x64` en `Foxhound.exe`.
5. Ejecuta `Foxhound.exe`, confirma **Tuning profile → `RTX 4060 Laptop Optimized`** y pulsa **Play** (Windows 11 x64 o Windows 10 22H2 + D3D12 Agility SDK, CPU AVX2, 32 GB RAM recomendados con archivo de paginación administrado por Windows).

---

## Roadmap, Changelog, Contribuciones y Créditos

- **Roadmap:** [ROADMAP.md](ROADMAP.md) (hitos de **20 FPS → 25 FPS → 30 FPS nativos**, corrección de parpadeos, streaming de texturas, reducción de tartamudeos, audio/latencia, memoria adaptativa y compatibilidad multi-GPU).
- **Changelog:** [CHANGELOG.md](CHANGELOG.md).
- **Contribuir:** [CONTRIBUTING.md](CONTRIBUTING.md) (`cargo xtask policy` obligatorio antes de cada PR).
- **Créditos originales y licencia:** Mismos créditos completos de `readmet3xt-lab/foxhound`, `Marvisak/VIctory` y todos los forks/colaboradores listados en [README.md](README.md), bajo licencia **`GPL-3.0-or-later`** ([LICENSE](LICENSE)).
