# Medición en la RTX 4060 Laptop

La referencia es el motor de `7281175` con el perfil de distribución del proyecto (LTO completo, una unidad de generación y x86-64-v3). El script de lanzamiento admite `-BenchmarkName` para conservar la identidad de cada ejecución. La edición `diag` sirve para investigar una escena y la edición `dist` para comparar rendimiento de juego.

## Primera sesión

Con el portátil enchufado, anotar el modo de energía, la pantalla, su frecuencia y la escena. Elegir un guardado repetible y un recorrido de 60 segundos con un principio y un final reconocibles. Hacer una pasada de calentamiento por el recorrido antes de medir. Los primeros encuentros con un pipeline se estudian por separado. Mantener la ruta del binario en cada serie porque el controlador NVIDIA puede separar la caché por ruta.

En PowerShell, desde el repositorio, asignar a `$juego` la ruta del ejecutable propio. Este ejemplo utiliza Series X a 1440p, un objetivo de 60 FPS y el escalado propio del título. Es un punto de comparación sin fotogramas generados. Registrar si la escena alcanza el límite de 60.

```powershell
$opciones = @{
    Exe = $juego
    Res = '1440'
    Dlss = 'off'
    More = @{ VICTORY_FRAME_INTERVAL_MS = '16.667' }
}
.\scripts\play-foxhound.ps1 @opciones -Build dist -BenchmarkName base-01
.\scripts\play-foxhound.ps1 @opciones -Build diag -BenchmarkName diagnostico-01 -TraceAfterSeconds 90
```

El tiempo de captura cuenta desde la inicialización del cronómetro interno de la traza. Ajustar el segundo con una pasada piloto para que caiga dentro de la escena. Salir del juego después de la captura. Cada ejecución crea una carpeta en `%LOCALAPPDATA%\victory\logs` con el log, la revisión, las huellas SHA-256 del motor y del juego, el controlador y las variables de FoxHound. En diagnóstico se añaden la traza JSON y el informe de la cadena de esperas de 12 fotogramas. El límite interno de 1024 envíos puede dejar una traza GPU parcial en escenas muy densas.

## Lectura y comparación

- Comparar al menos tres pasadas por variante, alternando original y cambio sobre el mismo guardado, con los mismos ajustes y ventanas de juego. Excluir menús y cargas mediante los tiempos de entrada y salida de la escena. Usar los FPS del periodo (fotogramas / segundos) y los percentiles de los intervalos entre presentaciones. El log da p50, p95, p99 y pausas por ventana. Mantener esos percentiles por ventana o analizar intervalos individuales de la traza. Promediar percentiles no produce el percentil de toda la sesión.
- En el informe de diagnóstico, seguir la cadena que termina en la presentación. Contrastar preparación de envíos, esperas de trabajadores y tiempo activo de la GPU. Los tramos de hilos concurrentes se solapan. En el log, contrastar milisegundos y MB de copias, texturas y retornos por fotograma con memoria local, presupuesto DXGI y uso compartido. El tiempo CPU de preparar una copia incluye trabajo distinto del tiempo físico del bus.
- Probar primero `VICTORY_FAST_CORES=1` frente al valor original 2 si las esperas de los ayudantes dominan. Si dominan las transferencias, estudiar qué recursos se suben o regresan repetidamente antes de cambiar su ubicación. Si domina la GPU, localizar los pases costosos antes de cambiar la traducción Wave64 sobre Wave32. Verificar agua, sombras y materiales en el mismo punto.
- Comparar DLSS con FG apagado y luego FG con idéntico modo DLSS. Documentar resolución interna y de salida, activación real en el log, FPS del motor e imágenes presentadas. Para afirmar una mejora de latencia entrada-pantalla hace falta medir esa cadena, por ejemplo grabando a alta velocidad una entrada visible y su primera respuesta en pantalla.
- Conservar un cambio solo si su efecto supera la variación entre repeticiones y conserva estabilidad y calidad. Validar también en una sesión larga cuando se modifique la residencia. Los resultados de la RX 7900 XTX y la RTX 4070 SUPER en `findings.md` son antecedentes de otras máquinas.
