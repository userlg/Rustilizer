# Rustilizer: plan de mejora

Fecha: 2026-11-01. Revisión propia más consulta independiente a ChatGPT (Codex CLI 0.166). Se aplica a `D:\Projects\RUST\Rustilizer`, rama `improvement/phase-0`. Estado actualizado al commit `5443e48`.

`[x]` significa implementado. Lo que solo se puede comprobar con audio y ventana reales está en [Comprobación manual](#comprobación-manual) y sigue sin verificar.

## Punto de partida (antes de aplicar el plan)

- **Tests:** los 9 pasan, pero solo cubren lo básico. Un tono de 100 Hz se da por bueno con `bass > 0.0`.
- **Calidad:** 28 avisos de Clippy y 115 diferencias de `cargo fmt`.
- **Git:** 17 archivos sin confirmar con trabajo de silencio y atajos, sin remoto y sin CI.
- **Arquitectura:** se mantiene. Las capas `audio / theme / visualizers / ui / config` y el patrón Strategy con `Visualizer` y `VisualizerFactory` bastan para todo lo de este plan.

## Fallos confirmados

Medidos con un programa de prueba externo que usa la librería, sin tocar el repo.

| Fallo | Dónde | Resultado medido |
| :--- | :--- | :--- |
| El DSP usa la frecuencia de la configuración, no la del dispositivo | `app.rs:34`, `app.rs:199`; `set_sample_rate` no tiene llamadas | Un tono de 1 kHz cae en la barra de 425-470 Hz si se elige 22050 en un dispositivo de 48 kHz |
| Las bandas no son las documentadas | `dsp.rs:138-139`, `metrics.rs:9-13` | El bajo termina en 73 Hz (documentado: 250) y los medios en 1861 Hz (documentado: 4000) |
| `smoothing` funciona al revés | `filter.rs:78` | Llegar al 90 % tarda 22 frames con 0.1 y 1 frame con 0.9 |
| El AGC depende de los FPS | `filter.rs:55-57` | Mismo audio tras 1 s: 0.290 a 30 FPS, 0.514 a 144 FPS |
| La caída es más rápida a más FPS | `filter.rs:81`, `dt.max(0.016)` | Tras 1 s de silencio queda 0.200 a 60 FPS y 0.000 a 144 FPS |
| Detector de beats sin flanco ni pausa | `dsp.rs:167-168` | 23 "beats" en un tono constante, seguidos desde el frame 0 |
| El componente DC cuenta como sonido | `dsp.rs:117`, la barra 0 empieza en el bin 0 | Una entrada solo con DC da `has_sound = true` |
| Barras graves duplicadas | `dsp.rs:117-118` | 7 pares de barras vecinas usan los mismos bins (FFT 2048 a 48 kHz) |
| Un campo nuevo en la configuración borra todas las preferencias | `config.rs:5`, sin `serde(default)` | Un JSON parcial no carga y se vuelve a los valores por defecto |

Confirmados leyendo el código:

- **Ajustes sin efecto:** `fps_limit`, `background_opacity` y `background_image_path` nunca se leen fuera de la configuración y el diálogo.
- **Pantalla completa:** `is_fullscreen` se guarda, pero no se aplica al arrancar. La app abre en ventana sin barra de título hasta pulsar F11.
- **Cambio de dispositivo:** si falla, se pierde la captura que funcionaba (`capture.rs:56`). Elegir el dispositivo con `contains` puede coger otro de nombre parecido (`capture.rs:72`, `capture.rs:83`).
- **Dispositivos por frame:** `list_devices()` consulta WASAPI en cada frame con Preferencias abierto (`settings_dialog.rs:48`).
- **Doble arranque:** con dispositivo guardado, la captura se inicia dos veces (`capture.rs:29`, `app.rs:29`).
- **Hilo de audio:** usa un mutex, `rotate_left` y, en I16/U16, un `Vec` por callback. La UI clona 4096 muestras por frame.
- **Efectos en bucle:** `frequency_rings.rs:49` crea anillos en cada frame con `bass > 0.4`. `circular.rs:55` hereda el fallo de beats.
- **Física por frame:** `particles.rs:63` y `particles.rs:97` amortiguan por frame, no por tiempo.
- **Botón verde:** siempre maximiza y nunca restaura (`titlebar.rs:82`).
- **Osciloscopio:** no es un Lissajous real. Compara dos mitades de la misma señal mono (`oscilloscope.rs:75-76`).

**Confirmado con audio real:** al cortar el audio de golpe, el buffer se queda congelado (`rms=0.00647`, `has_sound=true`, sin cambios durante 5 s). Se corrige en la tarea 1.1.

**Encontrado en la misma prueba:** con sonido real pero bajo (`rms≈0.0015`), `has_sound()` da `false`, porque la puerta de ruido absoluta de `filter.rs` lo anula. Se aborda en la tarea 2.6.

## Opinión de ChatGPT

Coincidimos en la mayoría de fallos y en lo principal: no reescribir, no cambiar de framework y no añadir plugins dinámicos. Aportó el fallo del botón verde, `peak_hold` sin uso, la conversión I16 y la prueba de render sin ventana.

Descarté estas afirmaciones suyas tras comprobarlas:

| Afirmación | Por qué no entra |
| :--- | :--- |
| El loopback no funciona con `build_input_stream` | cpal 0.15.3 activa `AUDCLNT_STREAMFLAGS_LOOPBACK` en dispositivos de salida (`host/wasapi/device.rs:570-571`) |
| `fft_size = 0` provoca un panic | Probé 0, 1 y 3: sin panic y sin NaN. Validar sigue siendo necesario porque el resultado no tiene sentido |
| La lluvia debe seguir durante el silencio | 12 de 14 visualizadores usan `has_sound()`. Quedarse quietos en silencio es una decisión del proyecto, no un fallo |
| No hay SIMD | `rustfft` lo trae activado por defecto con detección en ejecución (de memoria, confirmarlo en la fase 5) |
| Priorizar el mutex envenenado | Con `panic = "abort"` en release no puede ocurrir |

## Tareas

Tamaño: S (menos de 1 h), M (unas horas). Cada fase queda en su propio commit.

### Fase 0: base segura

- [x] **0.1** Confirmar los 17 archivos pendientes como punto de partida. S
- [x] **0.2** Quitar `Cargo.lock` de `.gitignore` y versionarlo, porque es una aplicación. S
- [x] **0.3** Pasar `cargo fmt` en un commit aparte y dejar Clippy sin avisos. Verificar con `cargo clippy --all-targets -- -D warnings`. S
- [x] **0.4** Añadir un test de render de los 14 visualizadores con `egui::Context::run`, sin ventana. Incluir `spectrum_bars`, que hoy hace panic con un espectro vacío (no se da en uso normal). S

### Fase 1: captura fiable

- [x] **1.1** Reproducir el buffer obsoleto al pausar. Confirmado. Devolver silencio tras 150 ms sin paquetes. Falta verificarlo en el exe reproduciendo y pausando música. M
- [x] **1.2** Pasar la frecuencia real del dispositivo al DSP y reconstruirlo al cambiar de dispositivo. Eliminar el selector de frecuencia y `config.sample_rate`. Test: el tono cae en su barra a 44.1 y 48 kHz. M
- [x] **1.3** Separar `start_configured` y `select_device`: devuelven o guardan el error, conservan el stream anterior hasta tener el nuevo, comparan nombres exactos y no arrancan dos veces. Mostrar el error en Preferencias, porque `eprintln!` no se ve en release. M
- [x] **1.4** Detectar la pérdida del dispositivo desde `err_fn` y volver al dispositivo por defecto. Falta verificarlo en el exe desconectando unos auriculares. M
- [x] **1.5** Aligerar el callback: buffer circular, conversión sin `Vec` usando `cpal::Sample`, y lectura sobre un buffer reutilizable. Sin dependencias nuevas salvo que una medición lo justifique. Extraer funciones puras para probar la mezcla a mono y los valores extremos. M

### Fase 2: DSP correcto

Depende de 1.2. Todas las tareas añaden tests con tonos y tiempos fijos.

- [x] **2.1** Calcular las bandas en Hz según la frecuencia real y precalcular los rangos de bins. Excluir el DC e interpolar las barras graves que hoy se duplican. M
- [x] **2.2** Hacer que más `smoothing` signifique más suavizado, y que afecte a la caída. Reajustar el valor por defecto a ojo, porque cambia el aspecto. Falta la valoración visual. S
- [x] **2.3** Basar el AGC, el ataque y la caída en `dt`. Test: mismo resultado a 30, 60 y 144 FPS, con tolerancia. M
- [x] **2.4** Detectar beats por flanco, con pausa mínima por tiempo e historial medido en segundos. Tests: un tono constante da como máximo 1 beat y un tren de 10 kicks da 9 o 10, a 30, 60 y 144 FPS. M
- [x] **2.5** Eliminar lo que nadie usa: `peak_hold`, `current_gain` y `CavaFilter::resize`. Corregir el comentario de "RMS" en `volume`, que no es RMS. S

- [x] **2.6** Evitar que el sonido bajo cuente como silencio: revisar la puerta de ruido absoluta y los umbrales de `has_sound()`. Test con un tono de `rms≈0.0015`. S

### Fase 3: visualizadores

Depende de 2.3 y 2.4.

- [x] **3.1** Pasar la amortiguación de `particles` a tiempo: `drag.powf(dt * 60.0)`. S
- [x] **3.2** Limitar la creación de anillos y ondas por tiempo en `frequency_rings` y `circular`. S
- [ ] **3.3** Dar al osciloscopio L/R reales mediante `AudioMetrics.left/right` y la captura, para que sea un Lissajous de verdad. M

### Fase 4: configuración y ventana

- [x] **4.1** `#[serde(default)]` ya está hecho. Falta `AppConfig::validate()` (FFT en lista permitida, rangos en gain y smoothing), con ruta inyectable para tests. Escritura atómica con archivo temporal y renombrado. M
- [x] **4.2** Aplicar `fps_limit` con `request_repaint_after`. `background_opacity` y `background_image_path` ya se eliminaron al añadir el fondo transparente. S
- [x] **4.3** Aplicar `is_fullscreen` al arrancar y hacer que el botón verde alterne. Comprobar que la ventana sin marco se puede redimensionar y, si no, añadir `BeginResize`. S
- [x] **4.4** Listar dispositivos al abrir Preferencias, no en cada frame. No repintar con la ventana minimizada. S
- [ ] **4.5** Separar los atajos en una función pura de entrada a acciones, con tests. Ctrl+V ya funciona con cualquier contenido en el portapapeles (`PasteShortcut`). S

### Fase 5: documentación fiel

- [x] **5.1** Medir CPU y RAM con un método repetible, y publicar solo esas cifras. El arranque no se midió y se quitó del README. S
- [x] **5.2** Corregir el README y `PROJECT_CONTEXT.md`:
  - Ruta real de la configuración: `%APPDATA%\Rustilizer\Rustilizer\config\config.json`.
  - Quitar lo falso: "lock-free", "zero-allocation", "Zero Latency", WGPU, manifiesto high-DPI, barra lateral en Preferencias y persistencia de fósforo.
  - Quitar la insignia "build passing", que no apunta a nada, y las de rendimiento sin medir.
  - Corregir la URL de clonado y unificar la versión de Rust (dice 1.80 y 1.88).
  S
- [x] **5.3** Registrar las decisiones en `AUDIT_LOG.md`. S
- [ ] **5.4** Cuando exista un remoto, añadir CI en Windows con fmt, clippy y test. S

## Revisión senior (ChatGPT, rol de desarrollador con 15 años)

Cada hallazgo se comprobó antes de aceptarlo. Los tests citados están en `tests/`.

### Aceptados

| Hallazgo | Evidencia | Cambio | Comprobación |
| :--- | :--- | :--- | :--- |
| Mutex en el callback de audio | La [documentación de cpal](https://docs.rs/cpal/0.15.3) describe un hilo dedicado de alta prioridad; [rtrb](https://docs.rs/rtrb) es wait-free | Cola `rtrb` | `capture_tests`, `alloc_tests` |
| Faltan formatos de muestra | `open_device` solo aceptaba tres | I8, I32, U8, U32 y F64 | `test_ring_converts_integer_formats_to_full_scale` |
| Se consulta WASAPI en cada frame con Preferencias abierto | Lectura de `settings_dialog.rs` | Lista al abrir | Manual |
| Bandas, DC y barras duplicadas | Medidos arriba | Rangos en Hz | `test_each_tone_activates_only_its_own_band`, `test_dc_offset_alone_is_silent` |
| Dependencia de los FPS | Medida arriba | Constantes de tiempo | `test_bars_respond_the_same_at_any_frame_rate` |
| Repintado sin límite | La [documentación de egui](https://docs.rs/egui/0.29.1) recomienda `request_repaint_after` para evitar redibujados | `next_repaint_delay` | `window_tests`; de 11-13 % a 1,4-1,8 % de un núcleo sin audio |
| Ventana sin bordes para redimensionar | `decorations(false)` sin `BeginResize` | `window_resize.rs` | `window_tests` y manual |
| Guardado no atómico y errores ignorados | `let _ = config.save()` | Temporal y renombrado, errores visibles | `config_tests` |
| Valores inválidos en la configuración | Sin validación | `validated()` | `test_load_replaces_values_the_app_cannot_use` |
| El release pasaba sin recursos | `build.rs` solo avisaba | Falla en release | Lectura |
| README con cifras sin base | 70-135 MB medidos contra 24-32 MB anunciados | Solo cifras medidas | Este plan |

### Rechazados

| Hallazgo | Motivo |
| :--- | :--- |
| Identificador estable de dispositivo | cpal 0.15.3 solo ofrece `name()` |
| Manifiesto DPI | winit activa per-monitor v2 en tiempo de ejecución. Solo se corrigió la documentación |
| Reintentos en bucle tras fallback | Sobran con un stream activo. Sí se añadió volver al dispositivo elegido cada 2 s |
| Calibrar las barras en dB | El AGC las normaliza. Se documentan como relativas |
| Proteger `process` de un slice vacío | La app no llega a ese caso, y el código ya no falla con él |
| Optimizar el dibujado | Sin medición que lo señale como cuello de botella. El propio revisor pedía medir antes |
| Cambiar Ctrl+X y Ctrl+V | Decisión del dueño, no un fallo |
| Añadir más opciones a la interfaz | El dueño la quiere simple |
| Snap Layouts | Solo Windows 11, y el equipo usa Windows 10 |
| Citar a Microsoft sobre el silencio del loopback | La página citada no lo dice. El comportamiento se apoya en una medición propia |

No se pudo confirmar el artículo de Ross Bencina sobre audio en tiempo real que citó el revisor (la descarga falló), así que el cambio no se apoya en él.

## Comprobación manual

Sin verificar: requiere música real y uso de la ventana.

- [ ] La animación sigue la música, se detiene al pausar y vuelve al reanudar.
- [ ] Las barras tienen buen aspecto con el suavizado por defecto (0.25).
- [ ] Los efectos de beat (anillos, onda circular) siguen el ritmo.
- [ ] La ventana se redimensiona por bordes y esquinas, sin robar clics a los botones.
- [ ] El botón verde y el doble clic en el título alternan maximizar.
- [ ] Desconectar y reconectar unos auriculares vuelve al dispositivo elegido.
- [ ] Sin sonido, el indicador muestra cerca de 10 FPS, y al volver el sonido sube al límite.

## Decisiones tomadas

- **Silencio:** los visualizadores se quedan quietos, como ya hace el trabajo pendiente.
- **Frecuencia de muestreo:** se elimina el selector. La real es la del dispositivo.
- **Sin cambios en** `egui`, `cpal`, las capas o el trait `Visualizer`. Sin shaders ni optimización de dibujado sin medir antes.

## Otra copia del proyecto

Existe otra copia en `C:\Users\Kike\Desktop\Rustilizer`, y es la que tiene indexada `codebase-memory-mcp`. No la revisé. Este plan se aplica solo a `D:\Projects\RUST\Rustilizer`.
