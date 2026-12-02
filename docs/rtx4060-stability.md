# Estabilidad y almacenamiento de FoxHound

## Coordinación y caché operativa

- La rama `codex/rtx4060-stability` parte de `4ba8d26`. Ambos lanzadores usan para distribución `target\foxhound-windows-x64\victory.exe` en esta instalación. Los perfiles `release` y `diag` permanecen disponibles como compilaciones independientes.
- `run --execute`, `shaders` y el coordinador de `warm` comparten un mutex de Windows entre rutas de instalación. Los trabajadores heredan el Job Object desde que nacen. El siguiente arranque comprueba la desaparición del trabajo anterior. Las versiones antiguas de los binarios preceden a ese protocolo.
- Ambos lanzadores buscan primero pipelines usados al inicio. La preparación completa sigue disponible mediante `victory warm`. En máquinas de hasta 32 GiB, la precarga usa dos trabajadores por defecto. Antes de cada lote comprueba un margen de 3 GiB de compromiso y 768 MiB de RAM física. Conserva resultados exitosos. Los fallos nuevos quedan pendientes de reintento y el historial anterior se conserva.
- La configuración local del lanzador gráfico apunta a `D:\FoxhoundCache`. El script también elige esa carpeta cuando existe, con opción de indicar `-CacheDir`. El compilador y el enlazador reciben `TEMP` y `TMP` dentro de `target\build-temp` durante la construcción del paquete. Los artefactos y perfiles de compilación se alojan en D: en este checkout.
- Validación en esta máquina mediante la prueba de contención de Windows y un lanzamiento `-NoPrepare` con un mutex ocupado. El paquete `dist + PGO` compiló con el perfil de Gemini y se instaló tras preservar una copia del paquete `4ba8d26`. Se ejecutó dos veces `warm --used` desde la ruta operativa con bindless y early depth activos. Ambos intentos reconocieron la huella `b777b801da12f91f` y tenían cero pipelines pendientes. La comparación directa del catálogo con `warm-done.txt` confirmó las 83.845 claves. Quedan por medir la estabilidad durante la partida y los FPS.

## Inventario del 1 de diciembre de 2026

Al iniciar la auditoría había **1,98 GiB libres en C:** y **47,20 GiB en D:**. Los tamaños siguientes corresponden a contenido lógico medido. El espacio libre también cambia con la paginación, cachés de otras aplicaciones y las compilaciones en curso.

| Ubicación | Tamaño aproximado | Uso y disposición |
|---|---:|---|
| `D:\FoxhoundCache` | 6.225 MiB | Caché operativa. 3.854 MiB de shaders/DXIL, 1.433 MiB de pipelines y 938 MiB de imágenes. Contiene la biblioteca operativa, catálogos y varias huellas de precarga, incluidas dos de 83.845 claves. Conservar. |
| `<PREVIOUS_CACHE_DIR>` | 2.283 MiB | Caché previa del lanzador gráfico. Entre sus shaders hay 44.885 archivos idénticos por ruta relativa y SHA-256 (1.835.035.199 bytes) y 6.711 rutas ausentes de la caché operativa. Los ficheros `host-pipelines.bin` y las listas de samplers tienen tamaños diferentes. Se conserva el histórico completo, incluidos esos duplicados. |
| `%LOCALAPPDATA%\NVIDIA\DXCache` y `OptixCache` | 40.745 y 146 MiB | Cachés globales del controlador. Conservar completas. |
| `%LOCALAPPDATA%\D3DSCache` | 8,16 MiB en 113 archivos | Caché global de Direct3D. Fuera de la limpieza. |
| `%LOCALAPPDATA%\victory\logs` y `foxhound\logs` | 572 y 57 MiB | Resultados y registros de partidas. Conservar. También se preservan guardados, archivos del SDK y dependencias. |
| `<REPO_ROOT>\target\{debug,diag,dist,release,pgo-gen}` | 9.386 MiB en conjunto | Compilaciones y dependencias. Preservar binarios, PDB, perfiles de referencia y paquete anterior. Proponer solo subdirectorios regenerables específicos. |
| `target\pgo-data`, `target\pgo-data-arch`, `target\pgo-profraw-arch` | 13, 16 y 23 MiB | Perfiles de las rondas anteriores, perfil combinado actual y entradas del entrenamiento. Conservar. |
| `%USERPROFILE%\.cargo` | 386 MiB en binarios y registro | Herramientas y dependencias compartidas. Fuera de la limpieza. |

## Candidatos sujetos a autorización

| Ruta | Tamaño lógico | Utilidad y motivo |
|---|---:|---|
| `<REPO_ROOT>\target\debug\incremental` | 3.828 MiB, medidos tras las pruebas | Acelera recompilaciones de desarrollo. Cargo puede reconstruirlo. |
| `<REPO_ROOT>\target\diag\build` y `diag\.fingerprint` | 118 MiB | Salidas de scripts de compilación y huellas de Cargo. Se regeneran y se preservan el ejecutable, símbolos y diagnósticos. |
| `<REPO_ROOT>\target\release\build` | 114 MiB | Artefactos intermedios regenerables de la compilación de referencia. |
| `<REPO_ROOT>\target\pgo-gen\release\build` | 67 MiB | Artefactos intermedios regenerables. Se conservan los perfiles y el ejecutable instrumentado. |
| `<REPO_ROOT>\target\measure-test-1593315f54b64400ba9a707452ecf13b` | 24 KiB | Prueba sintética histórica de captura. Ya validada. |
| `%LOCALAPPDATA%\CrashDumps\victory.exe.21412.dmp` | 160 MiB | Volcado anterior. Eliminable si se da por cerrado su diagnóstico. |
| `%LOCALAPPDATA%\CrashDumps\victory.exe.33264.dmp` | 162 MiB | Volcado del OOM investigado. Candidato opcional si se renuncia a analizar su pila de asignación. |

## Limpieza realizada el 1 de diciembre de 2026

Tras la autorización se retiraron los seis directorios regenerables enumerados en D: y el volcado antiguo `victory.exe.21412.dmp` en C:. Se comprobó la apertura exclusiva de cada archivo y la ausencia de procesos de FoxHound y de compilación antes de retirar los candidatos. Se conserva `victory.exe.33264.dmp` para investigar el fallo de memoria.

| Disco | Bytes lógicos retirados | Espacio libre antes | Espacio libre después | Aumento medido |
|---|---:|---:|---:|---:|
| C: | 168.230.846 | 2.177.884.160 | 2.346.049.536 | 168.165.376 bytes |
| D: | 4.327.014.417 | 49.699.377.152 | 53.733.830.656 | 4.034.453.504 bytes |

La huella del binario instalado coincidió con la del paquete de estabilidad. Se verificó la presencia de los perfiles PGO, el ejecutable de referencia y el volcado reciente. Después de la limpieza, `warm --used` abrió `D:\FoxhoundCache`, reconoció las 83.845 claves de la huella `b777b801da12f91f` y reportó cero pendientes.

## Perfil de recuperación del 2 de diciembre

El script admite `-LowMemory`. En Series S con DLSS Balanced, el perfil usa un objetivo de 30 FPS, dos compiladores de pipelines, ventanas con longitud conocida de 1 MiB, un pool de 32 snapshots y un presupuesto de 64 MiB para buffers de tamaño exacto. Desactiva la preasignación de buffers y el agrupamiento indirecto experimental. `-Fps` y `-More` permiten ajustar el perfil para otras pruebas.

```powershell
.\scripts\play-foxhound.ps1 -Exe $juego -SeriesS -Dlss balanced -LowMemory -NoPrepare
```

En la primera sesión con estos ajustes, FoxHound pasó del menú a la escena 3D y presentó 1.214 fotogramas nativos en 88,53 segundos de ventanas completas (**13,71 FPS**). En el arranque inmediatamente anterior, todavía con ventanas y pools mayores, una asignación de 4 MiB falló antes de perder el dispositivo. La sesión de recuperación alcanzó tan solo **355 MiB** de margen comprometido en una muestra. Es una configuración seleccionable con una primera carga comprobada, pendiente de validar en sesiones largas. La configuración de paginación de Windows se conservó.

## Orden de accesos UAV y revisión visual

El análisis de barreras introducido en `cbb3c7b` usaba el valor de lectura de shaders (`0x80`) como valor de acceso UAV (`0x10`). Esto permitía omitir barreras necesarias al encadenar escrituras y lecturas. FoxHound usa las constantes de Direct3D 12 y conserva la barrera cuando un acceso anterior o posterior es UAV. La prueba automatizada cubre escritura a lectura, lectura a escritura y escritura a escritura, además de omitir la barrera entre dos lecturas.

La corrección conserva el resto de las optimizaciones del perfil. Los avisos de shaders sin traducción para Wave32 y de texturas pendientes por presupuesto son causas independientes de posibles defectos. La comparación visual debe repetir la misma ubicación con el perfil de recuperación y comprobar rostros, edificios y sombras. [Constantes de acceso de Direct3D 12](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/ne-d3d12-d3d12_barrier_access)

Durante la prueba del paquete corregido, el jugador observó una reducción importante del parpadeo y una imagen más estable tras recorrer la escena. Persistieron defectos puntuales en el entorno, el rostro y la luz del pulgar al abrir el teléfono. En 59,56 segundos de ventanas completas al final del recorrido se presentaron 871 fotogramas nativos (**14,62 FPS**), 60 por encima de 100 ms y uno de 303,1 ms. Estos datos corresponden a la sesión observada. Una comparación de rendimiento requiere repetir el mismo recorrido.

## Audio del DSP

El DSP de radio admite buffers de entrada y salida solapados sin formar referencias incompatibles. La corrección copia la entrada a un bloque local solo en ese caso. Las cinco pruebas del DSP cubren la convolución directa, el silencio, la integración y el solapamiento total y parcial. Se conserva la ganancia previa. La distorsión de radio observada aún requiere una comparación con el mismo vehículo y emisora.
