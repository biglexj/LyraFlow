# 🎙️✨ LyraFlow v2.0.0 — Nueva generación nativa en Rust + GPUI

¡Llegó **LyraFlow v2.0.0**! Esta versión marca el salto completo a una aplicación nativa construida en **Rust + GPUI**, más rápida, compacta y fluida en el uso diario, manteniendo todas las capacidades de dictado inteligente e integración multimodal.

### 🌟 Novedades Destacadas

- ⚡ **Reescritura nativa en Rust + GPUI**: Arranque instantáneo, menor consumo de memoria y un instalador compacto para Windows (`LyraFlow-Windows-2.0.0.exe`).
- 🎨 **Temas Aurora y Clásico + Medidas base unificadas**: Elige entre el nuevo diseño **Aurora** o el estilo **Clásico**, en modos Automático, Claro u Oscuro, con ventana base `1080 × 760`, restauración de geometría y diálogo «Acerca de LyraFlow» compacto con efecto cristal.
- 🪟 **Segundo plano sin fricción**: Cerrar la ventana mantiene LyraFlow activo en la bandeja del sistema, con menú contextual adaptado al modo oscuro de Windows 11, arranque automático silencioso (`--minimized`) e instancia única por canal para no perder nunca tus atajos globales.
- 📊 **Indicador flotante transparente**: Pequeña barra flotante con 9 columnas animadas siempre visible sobre el escritorio sin robar foco, diferenciando visualmente reposo, escucha reactiva al volumen del micrófono, transcripción en curso y reintentos.
- 🧠 **Dictado multimodal, OCR y refinamiento**: Compatibilidad completa con **Gemini**, **OpenAI / compatibles**, **MiniMax** (`asr-1.0` + refinamiento) y **Whisper local**. Permite arrastrar archivos de audio o imágenes para transcribir/extraer texto, escanear modelos compatibles y usar el botón **Refinar** para mejorar transcripciones locales de Whisper conservando la copia refinada en el historial.
- 🔐 **Atajos resilientes y seguridad local**: Recuperación automática de atajos globales (`Ctrl + Espacio` para dictar y `Ctrl + Alt + Espacio` para cancelar), claves API cifradas con DPAPI por proveedor e historial persistente con retención configurable.

### 🔧 Detalles técnicos

- **Motor nativo**: Rust (edición 2024) + GPUI `0.2.2` con arquitectura en tres capas (`features`, `platform`, `ui`) y captura WAV mono a 16 kHz mediante `cpal` + `hound`.
- **Indicador de escritorio Win32**: Composición alfa por píxel (`UpdateLayeredWindow`) con antialiasing analítico y vigilante `HWND_TOPMOST` en segundo plano.
- **Aislamiento de canales**: Los entornos de desarrollo (`dev`) usan su propia identidad, almacenamiento local y puerto IPC sin interferir con la instalación estable ni su registro de autoarranque.
- **Edición histórica preservada**: La edición anterior en Kotlin Multiplatform (`v1.1.9`) se conserva de respaldo en la rama histórica `v-kmp`.
- **Descarga**: `LyraFlow-Windows-2.0.0.exe`, con su huella SHA-256 publicada en `SHA256SUMS.txt`.

### Soporte

- **Sitio oficial:** https://www.biglexj.com/
- **GitHub:** https://github.com/biglexj/LyraFlow

---

*LyraFlow v2.0.0 — Tu voz, ya bien escrita, ahora más ligera y rápida.*
