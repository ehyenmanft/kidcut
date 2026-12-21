# ✂️ KidCut - 8-Bit Pixel Video Studio

<p align="center">
  <img src="public/logo.png" alt="KidCut Logo" width="220" />
  <br>
  <b>Editor de video multicanal estilo CapCut con estética retro Pixel Art de 8 bits, grabador de pantalla y estudio de cámara con IA</b>
  <br>
  <i>Backend nativo en <b>Rust</b> · Ventana de escritorio <b>Tauri v2 (WebView2)</b> · Segmentación de fondo <b>ONNX offline</b></i>
</p>

---

## 🌟 Características Principales

### 🎬 Editor de Video Multicanal
- **Estética Retro 8-Bits** con 10 temas de interfaz (`Arcade Gold`, `Cyberpunk`, `Game Boy`, `Vaporwave`, `NES`, `Matrix`, `Dracula`, `Amber CRT`, `Genesis`, `Bubblegum`) y toggle CRT/Scanlines.
- **100 Efectos y Filtros** organizados en 7 categorías: Paletas Retro, CRT & Pantallas, Pixelación & Mosaico, Color & Cine, Óptica & Lentes, Atmósfera & Luz y HUDs & Overlays.
- **Edición Multicanal** con pistas de video (`V1`, `V2`...) y audio (`A1`, `A2`...), corte rápido (`Ctrl+B`), duplicación (`Ctrl+D`), superposición en `V2`, deshacer/rehacer, snapping magnético y manipulación directa en el lienzo.
- **Ecualizador de 5 Bandas por Clip**: `60 Hz · 250 Hz · 1 kHz · 4 kHz · 12 kHz` (±12 dB) con 7 presets (`Plano`, `Voz clara`, `Podcast / locución`, `Más graves`, `Brillo`, `Música (V)`, `Teléfono`).
- **Exportación HD y Conversor de 19 Formatos**: MP4 (H.264/H.265), WebM (VP9), MOV, MKV, AVI, GIF animado, WebP animado, MP3, WAV, M4A, FLAC, OGG, PNG, JPG, WebP, AVIF, BMP y TIFF.
- **Autoguardado y Restauración de Sesión** (`localStorage`), notificaciones Toast retro y guía de atajos (`?` / `Esc`).
- **Indicador nativo en vivo** en la cabecera: `RUST · <RAM> MB · FF:OK · IA:OK`.

### 🔴 Barra Flotante Nativa de Grabación (Win32)
- Visible en la **barra de tareas** y en la **bandeja del sistema** (con icono `icon.ico` y menú contextual), oculta automáticamente de sus propias grabaciones (`WDA_EXCLUDEFROMCAPTURE`).
- **Permanece activa** aunque cierres la ventana del editor KidCut.
- **Botones con icono + etiqueta y estado verde (ON) / rojo (OFF) con LED**:
  - `● / ■ REC / STOP` — Grabación de pantalla (`ddagrab` / `gdigrab`, encoder GPU `NVENC`/`AMF`/`QSV` o `libx264`) con **audio del sistema (WASAPI loopback)** y **micrófono (WASAPI)** por separado y mejora de voz FFT automática.
  - `⊞ ZONA` — Selector visual arrastrable de región en pantalla (alterna activar/limpiar).
  - `📷 CAM` — Incluye la cámara web PiP al grabar.
  - `🎨 FOND` — Abre la **burbuja flotante transparente de cámara** (sin necesidad de abrir el editor).
  - `🎙 VOZ` — Abre el widget en vivo de **KidNoez**.
  - `📸 FOTO` — Captura de pantalla PNG en `Videos\KidCut_Grabaciones`.
  - `📁 VER` — Abre la carpeta de grabaciones.
  - `✂ EDIT` — Abre el editor KidCut.
  - `✖ OCUL` — Oculta la barra en la bandeja.
- **Barra de estado en vivo con contador `MM:SS` / `HH:MM:SS`** durante la grabación e indicador de lo que está haciendo cada botón.

### 📹 Burbuja de Cámara Transparente & Estudio (Sin CRT)
- **Burbuja flotante sin bordes, transparente y siempre encima** (`320×320`, arrastrable, recorte centrado `cover` sin deformación).
- Al pasar el ratón aparecen **`⚙`** (abre el estudio de configuración) y **`✖`** (cierra la burbuja).
- **Segmentación de fondo en tiempo real 100 % offline** usando `selfie_segmentation.onnx` sobre `onnxruntime-web/wasm` (sin CDN ni servidores externos).
- **50 fondos virtuales / wallpapers dentro del área enmarcada**: `Real`, `Transparente` (solo tu silueta flotando), `Blur Suave / Medio / Fuerte`, estudios, oficinas, synthwave, vaporwave, cyber city, tokyo night, galaxia, aurora, matrix, arcade, océano, bosque, sakura, fuego, volcán y más.
- **90 estilos de borde/marco personalizables** (neones, degradados, brochazos, acuarela, tinta, puntos, spray, japonés/`kintsugi`/`torii-red`/`seigaiha`/`bamboo`/`shoji`/`zen-circle`, tech/`circuit-board`/`glitch-rgb`...) que siguen exactamente el perímetro de las **90 formas** sin desbordes.
- **Controles tipo Studio**: Color Marco 1 y 2, Grosor (`0–16 px`), Esquinas/Marco (`0–50 %`), Ángulo (`-45°` a `+45°`), Brillo y Contraste (`50–150 %`), Tamaño (`30–100 %`), Pos X/Y, Espejo y 8 filtros de color.

### 🎙️ KidNoez (Mejora de Voz en Vivo)
- Widget independiente ([voz/KidNoez.exe](voz/KidNoez.exe)) que permanece activo en bandeja/barra de tareas incluso con KidCut cerrado:
  - Captura WASAPI en vivo, supresión espectral de ruido, anti-acople dinámico, modo ASMR, EQ de 5 bandas, puerta, compresor, limitador y memoria compartida `KidNoez.Voice`.
- También incluye el CLI en Rust (`kidcut-rs/src/bin/kidnoez.rs`) para inspección y análisis FFT de archivos WAV (`--status`, `--show-presets`, `--preset <id>`, `--analyze <wav>`).

---

## 🚀 Inicio Rápido

### Opción 1: Ejecutable de Escritorio (Recomendado)
Haz doble clic en **`KidCut Studio`** en el Escritorio o directamente en **`KidCut.exe`**.

### Opción 2: Lanzador por Lotes
Haz doble clic en **`Launch-KidCut.bat`**.

### Opción 3: Compilar desde Código Fuente
```bash
# Instalar dependencias web
npm.cmd install

# Desarrollo frontend (Vite)
npm.cmd run dev

# Ejecutar pruebas del backend Rust
cd kidcut-rs && cargo test

# Compilar app de escritorio Tauri v2 (release)
cd src-tauri && cargo build --release

# Empaquetar versión portable completa (dist + Rust + KidNoez + ZIP)
powershell -ExecutionPolicy Bypass -File .\package.ps1
```

---

## 📁 Estructura del Proyecto

```text
ScreenCap/
├── KidCut.exe                     # App de escritorio Tauri v2 + Rust (14.2 MB)
├── Launch-KidCut.bat              # Lanzador rápido de Windows
├── package.ps1                    # Empaquetador de producción (Vite + Rust + ZIP)
├── icon.ico                       # Icono oficial pixel art
├── kidcut-rs/                     # Backend nativo en Rust
│   ├── Cargo.toml
│   ├── src/
│   │   ├── camera.rs              # Filtros PiP de webcam para FFmpeg
│   │   ├── config.rs              # Rutas, kidcut_camera.json y logs
│   │   ├── dto.rs                 # Contratos REST tipados (serde)
│   │   ├── ffmpeg.rs              # Motor FFmpeg multipista y progreso en vivo
│   │   ├── kidnoez.rs             # Config KidNoez.ini, presets EQ y dispositivos DirectShow
│   │   ├── launcher.rs            # Lanzador de ventanas y Explorador
│   │   ├── media_tools.rs         # Conversor de 19 formatos y ffprobe
│   │   ├── overlay.rs             # Barra flotante Win32 (iconos LED, timer, bandeja)
│   │   ├── recorder.rs            # Grabador ddagrab/gdigrab + región + recuperación
│   │   ├── region_picker.rs       # Selector visual de zona a pantalla completa
│   │   ├── security.rs            # Protección path traversal y sanitización
│   │   ├── segmenter.rs           # Estado ONNX y validación de 90 bordes / 10 formas
│   │   ├── server.rs              # Servidor Axum REST + HTTP Range + MIME .mjs/.wasm
│   │   ├── take_manifest.rs       # Manifiestos de toma y mezcla/recuperación
│   │   ├── voice_dsp.rs           # FFT 8192 pts, filtros notch y EQ biquad 5 bandas
│   │   ├── wasapi_capture.rs      # Captura nativa WASAPI loopback + micrófono (WAV)
│   │   └── bin/kidnoez.rs         # CLI Rust de KidNoez
│   └── tests/api_and_dsp.rs       # Suite de pruebas (17/17 pasando)
├── src-tauri/                     # Shell de escritorio Tauri v2 (WebView2)
│   ├── tauri.conf.json
│   └── src/main.rs                # Ventana principal, burbuja transparente y estudio
├── src/                           # Frontend web (Vite + Vanilla JS)
│   ├── engine/
│   │   ├── AudioEngine.js         # Mezclador Web Audio, EQ 5 bandas y SFX chiptune
│   │   ├── CameraStyles.js        # 50 fondos virtuales, 90 marcos y 10 formas
│   │   ├── PersonSegmenter.js     # Segmentación IA offline (onnxruntime-web/wasm)
│   │   ├── Compositor.js          # Motor de composición en canvas
│   │   ├── EffectsDatabase.js     # Catálogo de 100 efectos y transiciones
│   │   ├── EffectsEngine.js       # Implementación de efectos retro
│   │   ├── Exporter.js            # Exportación determinista
│   │   ├── GifEncoder.js          # Codificador GIF89a LZW
│   │   ├── NativeBridge.js        # Puente HTTP con el backend Rust
│   │   └── TimelineEngine.js      # Estado multicanal y reproducción
│   └── ui/
│       ├── AssetLibrary.js        # Medios, barra de grabación rápida y efectos
│       ├── AutoSave.js            # Autoguardado y restauración de sesión
│       ├── CameraBubble.js        # Burbuja flotante transparente
│       ├── CameraKidNoezModal.js  # Cámara Studio (sin CRT) y panel KidNoez/EQ
│       ├── ConvertModal.js        # Conversor de 19 formatos
│       ├── ExportModal.js         # Exportación HD
│       ├── HeaderBar.js           # Barra superior, temas y badge RUST/RAM
│       ├── InspectorView.js       # Inspector de propiedades y EQ
│       ├── PreviewCanvas.js       # Lienzo interactivo
│       ├── ShortcutsModal.js      # Guía de atajos (?)
│       ├── TimelineView.js        # Timeline multicanal
│       ├── Toast.js               # Notificaciones retro
│       └── VoiceRecorder.js       # Grabador de voz en el editor
├── voz/                           # Widget en vivo independiente KidNoez
│   ├── KidNoez.cs / KidNoez.exe
│   └── build.ps1
├── public/                        # Logo, icono, modelo ONNX y WASM offline
├── runtime/                       # ONNX Runtime y modelo de segmentación
└── release/                       # Carpeta portable y ZIP Windows
```

---

## 🔧 Requisitos del Sistema
- **Windows 10 / 11 (64-bit)** con **WebView2 Runtime** (incluido en Windows).
- **FFmpeg / FFprobe** instalados (detectados automáticamente en carpeta local, WinGet o `PATH`).
- Sin necesidad de .NET Framework extra, Node.js ni Electron para ejecutar el paquete portable.

---

## 📜 Licencia
MIT License — KidCut Studios.
