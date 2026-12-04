# 🎙️✨ LyraFlow — Historial de Versiones

📌 **Versión actual: `2.0.0` · Versión mínima requerida: `1.0.0`**

## [2.0.0] - 2026-11-30

LyraFlow v2.0.0 sustituye la aplicación de escritorio por una implementación nativa en **Rust (edición 2024) + GPUI 0.2.2**, optimizando rendimiento, tamaño de instalación y estabilidad en Windows:
- **Arquitectura Nativa en Tres Capas (`features`, `platform`, `ui`)**: Organización modular con entrada en `src/main.rs`, captura WAV 16 kHz mono (`cpal` + `hound`), coordinador de dictado con reintentos/respaldo y clientes HTTPS (`zed-reqwest` con `rustls-tls`) para Gemini, OpenAI-compatible, MiniMax y Whisper local (`whisper.cpp`).
- **Sistema de Temas Aurora y Clásico + Ventana Base `1080 × 760`**: Selector de identidad visual **Aurora** y **Clásico** con modos Automático, Claro y Oscuro, diálogo «Acerca de LyraFlow» con desenfoque modal (`modal_backdrop.rs`), persistencia de estado de ventana y medidas base alineadas al ecosistema.
- **Residencia en Bandeja del Sistema con Modo Oscuro Windows 11**: Botón cerrar que oculta la ventana principal a la bandeja manteniendo activos los atajos globales, menú contextual adaptado automáticamente al tema Claro/Oscuro del sistema (`uxtheme.dll` + `DWMWA_USE_IMMERSIVE_DARK_MODE`) e instancia única por canal (`49281` estable / `49283` dev).
- **Inicio Automático Silencioso (`--minimized`)**: Cuando arranca junto con Windows, la ventana nace oculta (`show: false`, `focus: false`) sin parpadeos y restaura correctamente sus dimensiones al abrir desde la bandeja o reactivar la instancia.
- **Indicador Flotante Transparente (`DictationOverlay`)**: Barra compacta de 9 columnas animadas con transparencia por píxel (`UpdateLayeredWindow`), sin robar foco ni bloquear clics (`WS_EX_NOACTIVATE | WS_EX_TRANSPARENT`), con estados diferenciados para reposo, escucha reactiva al nivel del micrófono, transcripción y fallo de intento, más vigilante periódico `HWND_TOPMOST`.
- **Aislamiento Total Entre `dev` y Versión Instalada**: Canal `dev` con carpeta `LyraFlow-Dev`, clave de inicio automático protegida, título `"LyraFlow (Dev)"` y clases Win32 independientes para no alterar ni sobrescribir la instalación estable.
- **Refinamiento Bajo Demanda para Whisper y Drag & Drop Multimodal**: Botón **Refinar** en el resultado reciente y en el historial para mejorar transcripciones de Whisper local con el proveedor de IA configurado, junto con soporte para arrastrar audios o imágenes (OCR).
- **Recuperación Automática de Atajos Globales**: Sondeo y re-registro automático cada 2 segundos en `WindowsGlobalShortcut` cuando otro proceso libera temporalmente la combinación ocupada.
- **Preservación Histórica en `v-kmp`**: La edición anterior en Kotlin Multiplatform (`1.1.9`) queda archivada en la rama histórica `v-kmp`.

## [1.1.9] - 2026-11-03

LyraFlow v1.1.9 corrige dos defectos reportados en el uso real de la 1.1.8: la atribución errónea de la cuota agotada y el bloqueo permanente del atajo global de dictado. Además, optimiza la experiencia de navegación en Ajustes, incorpora escalado visual responsivo en el panel principal y renueva por completo el instalador de Windows:
- **Rediseño Ergonómico y Adaptativo de Ajustes en Dos Columnas**: Distribución compacta en dos columnas a partir de 720 dp (con tipografía y espaciados ampliados en pantallas de alta resolución desde 1200 dp) que elimina el desplazamiento vertical innecesario. Las pestañas se alinean a la izquierda y el contenido se reorganiza en un flujo de uso sumamente estructurado:
  - *General*: Control de dictado con los atajos de inicio y cancelación en columnas paralelas con validación de conflictos en tiempo real, Comportamiento del sistema (inyección automática y arranque con Windows), Apariencia (tema) e Historial persistente.
  - *Modelos*: Desacoplamiento estructurado entre Conexión (proveedores de nube Gemini, OpenAI, MiniMax, clave API cifrada con DPAPI y URL de endpoint) y Transcripción (selector de modo Inteligente, Voz original o Personalizado con instrucciones contextuales, idioma de Whisper y funciones experimentales).
- **Escalado Responsivo del Panel de Dictado en Inicio**: El contenedor principal de dictado calcula su factor de expansión dinámica según el ancho y alto de la ventana, proporcionando un visualizador de onda y botones de acción con dimensiones proporcionales tanto en ventanas compactas como en monitores amplios.
- **La Cuota se Atribuye al Proveedor y al Modelo Reales**: El estado de cuota agotada deja de ser una bandera única y pasa a registrar el proveedor y el modelo que la consumieron. El aviso del panel principal y los mensajes de error nombran la selección vigente (por ejemplo `MiniMax (asr-1.0)`) en lugar de mencionar siempre a Gemini. El banner solo aparece cuando la cuota corresponde al proveedor y al modelo que están seleccionados en ese momento, y su descripción indica con verdad si el respaldo local está disponible o si toca actualizar la clave o cambiar de modelo.
- **El Atajo Global Vuelve a Responder Tras Agotarse la Cuota**: El registro del atajo global se crea una sola vez y quedaba apuntando a la instancia anterior del coordinador de dictado, de modo que al cambiar de modelo, proveedor o clave de API la interfaz y el atajo manipulaban estados distintos y el atajo dejaba de responder. Ahora el atajo resuelve siempre el coordinador vigente y, si detecta un estado de transcripción atascado sin petición viva que lo respalde, lo recupera en lugar de bloquearse.
- **La Cuota Deja de Bloquear a Otras Selecciones**: La cuota agotada queda acotada al proveedor y al modelo que la consumieron. Cambiar de proveedor o de modelo vuelve a intentar la transcripción en la nube de inmediato, en lugar de mantener el dictado local forzado durante toda la ventana de enfriamiento.
- **Ninguna Petición Queda Atascada**: Una petición cancelada abandonaba el estado de transcripción bloqueado, lo que dejaba el atajo inutilizable hasta reiniciar la aplicación. La cancelación y el error liberan ahora el estado de forma explícita.
- **HTTP 429 Unificado en OpenAI-compatible**: El límite de uso del protocolo OpenAI-compatible se reportaba como un error genérico y no activaba el respaldo local autónomo. Ahora se reconoce como cuota agotada y conmuta a Whisper local igual que el resto de proveedores.
- **Instalador de Windows en Español con la Identidad Visual de LyraFlow**: El instalador EXE de Windows se genera con la plantilla propia de Biglex en Inno Setup, en lugar de la plantilla por defecto de jpackage. El asistente se muestra íntegramente en español, con una sola pantalla de entrada (presentación, ruta editable y botón principal), la marca de LyraFlow, tema claro/oscuro automático según Windows, esquinas nativas de Windows 11 e icono centrado, y las pantallas nativas de progreso y de éxito.
- **«Ejecutar LyraFlow» al Terminar**: La pantalla final ofrece la casilla «Ejecutar LyraFlow» junto al botón «Finalizar», de modo que la aplicación queda lista para usarse en cuanto termina la instalación.
- **Instalación por Usuario, Sin Elevación y Sin Instalaciones en Paralelo**: La instalación se hace por usuario, no solicita permisos de administrador y se aplica en `%LOCALAPPDATA%\Programs\LyraFlow`. La identidad de actualización es estable entre versiones, así que cada versión nueva actualiza la anterior en el mismo directorio en lugar de convivir con ella.
- **Las Actualizaciones Ya No Terminan con «Ended Prematurely»**: Antes de reemplazar una versión anterior, el instalador cierra LyraFlow si sigue en ejecución, de modo que la actualización no falla por tener la aplicación abierta.
- **Migración desde el instalador anterior**: el asistente identifica y retira el MSI anterior de LyraFlow antes de instalar la versión nueva, conserva su ubicación y detiene la instalación si la retirada falla.

- **Historial que sobrevive al reinicio**: los dictados se guardan en este equipo durante el plazo elegido. Las 24 horas predeterminadas se conservan; al desactivar o limpiar el historial se elimina la copia guardada.
- **Instalación de Whisper más resistente**: si falla la consulta a GitHub, se intentan las fuentes de respaldo.
- **Mejor acceso con teclado**: la ruta del instalador es editable y el botón de eliminar una transcripción tiene una descripción accesible.

> [!IMPORTANT]
> **Estándar SemVer Flexible (Core-Docs v1.7.0):**
> - Se utiliza SemVer estándar (`MAJOR.MINOR.PATCH`) sin límites artificiales por dígito (segmentos mayores a 9 como `1.1.12` son 100% válidos).
> - Se incrementa `PATCH`, `MINOR` o `MAJOR` según el alcance real del cambio y compatibilidad, sin saltos forzados de versión basados únicamente en alcanzar un dígito 9.
> - **Nombres de Dulces para Versiones Mayores:** Cada versión mayor (`MAJOR`, ej. `2.0.0`) debe nombrarse con un nombre de dulce o postre al estilo de las versiones clásicas de Android en orden alfabético.

## [1.1.8] - 2026-10-21

LyraFlow v1.1.8 incorpora MiniMax como tercer proveedor de transcripción, añade un atajo global para cancelar el dictado en curso, recupera el indicador de estado inferior del escritorio y reorganiza la pantalla de Ajustes en dos pestañas:
- **Nuevo Proveedor MiniMax (asr-1.0 + refinamiento MiniMax-M3.1-Flash)**: Integración de MiniMax en el selector de proveedor mediante su transcriptor dedicado POST /speech_to_text, seguido de una segunda pasada de refinamiento textual vía /chat/completions para preservar el sistema de instrucciones de refinamiento de LyraFlow. Clave persistida y cifrada con DPAPI bajo MINIMAX_API_KEY mediante el mecanismo genérico por proveedor. Si el refinamiento falla se conserva la transcripción original sin perder el audio.
- **Atajo Global para Cancelar Dictado (Ctrl + Alt + Espacio por defecto)**: Registro de un segundo hotkey Win32 con identificador independiente (0x4C5A) junto al principal (0x4C59). Permite descartar el audio capturado sin transcribirlo ni insertarlo, y abandonar una petición en vuelo cancelando su Job de corrutina para impedir la inyección de texto en la aplicación equivocada. Validación de conflicto entre ambos atajos en Ajustes, en persistencia y en el grabador, con retorno al valor por defecto ante colisiones.
- **Recuperación del Overlay de Estado Inferior**: El JWindow de tipo UTILITY solo se re-mostraba ante cambios de estado o nivel de audio, por lo que cuando el gestor de ventanas lo ocultaba en reposo no volvía a aparecer. Se incorpora un vigilante periódico (~1.9 s) integrado en el Timer de dibujado que reactiva la ventana cuando deja de ser visible y reafirma su jerarquía con HWND_TOPMOST vía JNA, sin interferir con el estado minimizado.
- **Reorganización de Ajustes en Dos Pestañas (General / Modelos)**: División del catálogo en dos pestañas con reparto en dos columnas mediante BoxWithConstraints (corte en 900 dp, con retorno a columna única en ventanas angostas). Título y barra de pestañas quedan fijados fuera del área desplazable. General: apariencia, atajos, historial, pos-transcripción, inicio y acerca de. Modelos: proveedor, modelo, endpoint, credenciales, instrucciones de transcripción, idioma de Whisper y funciones experimentales.
- **Selector de Proveedor en Tres Columnas y Rejilla Responsive**: Distribución de los tres proveedores mediante FlowRow con peso uniforme, con repliegue automático a una columna en ventanas estrechas y tarjeta en orientación vertical para evitar el corte de títulos.

## [1.1.7] - 2026-09-04

LyraFlow v1.1.7 renueva la identidad visual de la aplicación con un nuevo icono más suave y estilizado, resuelve el fenómeno de bloqueo de ciclo de vida de ventana en Windows 11, personaliza el asistente de instalación con branding oficial y adopta la distribución exclusiva en ejecutables EXE:
- **Nueva Identidad Visual & Icono Suave**: Rediseño y suavizado del icono oficial de LyraFlow con líneas más armónicas, mejorando la estética y visibilidad en la barra de tareas, la bandeja del sistema (System Tray) y las ventanas flotantes.
- **Inmunidad al *Render Lifecycle Lock* en Windows 11**: Desacoplamiento e inicialización estrictamente perezosa de `LyraFlowStatusOverlay` tras el montaje de Compose Desktop, garantizando que la ventana principal emerja siempre visible y en primer plano nativo (`User32.SetForegroundWindow`).
- **Personalización Oficial del Instalador EXE (WiX Branding)**: Integración de recursos visuales de marca en el instalador de Windows (WiX con `ARPPRODUCTICON` para el panel de aplicaciones de Windows, `banner.bmp`, `dialog.bmp` y accesos directos con `LyraFlow.ico`).
- **Distribución Exclusiva en EXE (Zero-Friction Desktop Update)**: Estandarización a instaladores `.exe` (`LyraFlow-Windows-1.1.7.exe`) para una actualización in-app de un solo clic con reinicio automático transparente.
- **Canal de Desarrollo & Reactivación IPC Robusta**: Manejo optimizado de sockets de bucle local, reactivación fluida entre instancias y bypass automático en entornos de desarrollo.

## [1.1.6] - 2026-08-30

LyraFlow v1.1.6 estandariza la arquitectura de instancia única conforme a las directivas del ecosistema y reorganiza los recursos de identidad gráfica:
- **Instancia Única y Reactivación según Core-Docs**: Separación de identidades por canal de distribución (`stable` en puerto 49281 y `dev` en puerto 49283), eliminación de heurísticas frágiles en runtime, erradicación de flags de desarrollo en empaquetado de producción, despacho IPC ultrarrápido con salida limpia en código 0 y restauración nativa con foco forzado en Windows (`ShowWindow SW_RESTORE` y `SetForegroundWindow`).
- **Estandarización de Organización de Activos**: Migración y ordenamiento de recursos gráficos, iconos de identidad y capturas documentales bajo la estructura estándar de activos del ecosistema (`assets/branding/icons/` y `Docs/screenshots/`).

## [1.1.5] - 2026-08-16

LyraFlow v1.1.5 incorpora el escaneo dinámico de modelos de IA con guardado explícito, reconocimiento multimodal de imágenes por arrastre, garantía estandarizada de instancia única y optimización del ciclo de vida en desarrollo:
- **Descubrimiento Dinámico de Modelos & Botón 'Guardar modelo'**: Consulta y filtrado automático de modelos multimodales desde las APIs oficiales de Gemini y OpenAI con persistencia en caché local, preservación estricta de la selección del usuario (como Gemini 3.7) y botón dedicado **Guardar modelo** con colapso inteligente de la lista detectada para una interfaz limpia y despejada.
- **Reconocimiento Multimodal de Imágenes por Arrastre (Drag & Drop)**: Capacidad para arrastrar archivos visuales (`.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`, `.gif`) y de audio directamente a la aplicación para extraer texto visible mediante OCR inteligente y análisis multimodal.
- **Garantía Estandarizada de Instancia Única (Single-Instance Lock)**: Restauración y enfoque automático de la ventana en ejecución al volver a iniciar la aplicación desde el menú Inicio o accesos directos, evitando la duplicación de procesos y colisiones de recursos.
- **Optimización de Ciclo de Vida & Auto-Recuperación de Cuota**: Desbloqueo automático tras 60 segundos de enfriamiento al alcanzar límites temporales por minuto (HTTP 429), vaciado exhaustivo del búfer de captura PCM y arranque instantáneo en modo desarrollo con inicialización perezosa de pares nativos AWT y carga segura de icono.

## [1.1.4] - 2026-08-04

LyraFlow v1.1.4 optimiza la invocación nativa de Whisper local, incorpora la desactivación independiente de proveedores y refina la simetría de los diálogos M3 Expressive:
- **Calibración Nativa de Whisper Local (`-l es`, `-t`, `-nt`, `-np`, `--prompt`)**: Erradicación completa de traducciones no deseadas al inglés y congelamientos por silencios mediante forzado de idioma español, supresión de marcas de tiempo, multithreading adaptativo a la CPU (2-8 hilos) y prompt contextual inicial.
- **Desactivación Independiente de Proveedores (Nube / Whisper)**: Posibilidad de activar/desactivar Gemini o Whisper local desde los diálogos de modelo y la pantalla de ajustes para forzar dictado 100% offline directo sin llamar a APIs externas.
- **Simetría y Diseño M3 Expressive en Diálogos**: Rediseño limpio de los botones en `ModelSelectorDialog` y `WhisperModelDialog` con alineación del botón de activación/desactivación a la izquierda en rojo y alternancia dinámica entre `Cerrar` e `Instalar` a la derecha.

## [1.1.3] - 2026-08-03

LyraFlow v1.1.3 introduce la conmutación autónoma por agotamiento de cuota, sistema de reintentos inteligentes y el motor canónico de auto-actualización in-app:
- **Fallback Inteligente de 3 Intentos**: Reintento automático transparente en Gemini ante fallos temporales de red/timeout; si el segundo intento con Gemini falla, conmuta automáticamente a **Whisper local** como 3er intento de respaldo.
- **Transcripción Autónoma por Cuota Agotada (HTTP 429)**: Al detectar `QuotaExhaustedException`, conmuta inmediatamente a Whisper local y opera de forma autónoma hasta renovar la clave API.
- **Selector Interactivo de Variantes Whisper**: Gestión y descarga entre los 5 modelos de Whisper local (`Tiny`, `Base`, `Small`, `Medium`, `Large`) con distintivo de modelo activo.
- **Auto-Actualización Canónica (`UpdateModalDialog`)**: Modal adaptativo al 80% de ancho con notas sanitizadas, barra de progreso de descarga en tiempo real en MB/% y auto-instalación/reinicio.
- **Experiencia Continua en "Acerca de"**: Comprobación síncrona dentro del modal de "Acerca de" sin cierre de ventana.
- **Inmunidad a Deadlocks GPU/Skiko**: Compatibilidad explícita de renderizado gráfica en Windows (`-Dskiko.renderApi=SOFTWARE_COMPAT`).

## [1.1.2] - 2026-08-02

LyraFlow v1.1.2 optimiza el motor de auto-actualización silencioso con cierre forzado de instancias activas y auto-reinicio sin fricción:
- **Cierre Silencioso de Instancia Previa**: El instalador finaliza limpiamente cualquier proceso activo `LyraFlow.exe` antes de proceder con la actualización pasiva, previniendo bloqueos de archivos en uso.
- **Auto-Reinicio Automático de Ejecutable**: Cadena de ejecución en segundo plano que espera el término del instalador para volver a abrir automáticamente la aplicación recién actualizada.
- **Sincronización de Plantillas Maestras**: Actualización de límites de tamaño de archivo (800-1200 líneas) e integración con los estándares del ecosistema `biglexj`.

## [1.1.1] - 2026-08-02

LyraFlow alcanza la versión menor 1.1.0 incorporando dictado multimodal inteligente, atajo global de voz original, auto-actualizador silencioso in-app, garantía de instancia única optimizada y persistencia completa de interfaz:
- **Pestañas de System Prompt (*Voz Original* vs *Inteligente*)**: Selector en formato pill M3 Expressive para alternar entre transcripción inteligente procesada por IA o transcripción literal (*Voz original*) sin refinar ni modificar palabras del usuario.
- **Auto-Migración Reactiva al Ingresar API Key**: Al pegar o escribir una clave API por primera vez, la interfaz migra automáticamente de *Voz original* a *Inteligente* respetando las preferencias posteriores del usuario.
- **Auto-Actualización In-App Silenciosa (Fricción Cero)**: Comprobación background al iniciar la app. Al pulsar *"Actualizar ahora"*, descarga el paquete ejecutable en segundo plano mostrando el progreso real en MB/porcentaje y ofrece el botón *"Instalar y Reiniciar 🚀"* para actualizar en caliente de forma totalmente pasiva y silenciosa.
- **Single-Instance Lock con Socket Listener Ping & Bypass Dev**: El sistema de instancia única previene duplicados en producción enfocando la ventana activa al relanzar la app, reconociendo el flag `-Dlyraflow.dev=true` para permitir desarrollo y pruebas simultáneas.
- **Persistencia de Dimensiones y Estado de Ventana (Sección 5)**: Memoria transparente de ancho, alto y estado de maximizado entre sesiones para restaurar exactamente la geometría elegida por el usuario.
- **Catálogo Oficial GPT-5.6 (OpenAI / Compatible)**: Actualización de modelos predeterminados a la serie GPT-5.6 (`gpt-5.6-luna`, `gpt-5.6-terra`, `gpt-5.6-sol`, `gpt-audio-5.6`) con migración automática de claves y nombres antiguos guardados en preferencias.
- **Importación Directa por Arrastre (Drag & Drop)**: Soporte completo para arrastrar archivos de audio (`.wav`, `.mp3`, `.m4a`, `.ogg`) directamente sobre la ventana principal para iniciar la transcripción instantánea.
- **Pestaña de Historial Temporal & Retención Configurable**: Persistencia local en memoria/SQLite con vista dedicada de dictados recientes, borrado individual, copia en 1 clic y selector de retención (24 horas, 7 días, 30 días o ilimitado).
- **Integración con Feedback Center**: Botón en modal "Acerca de" con enlace directo a GitHub Issues para reporte transparente de errores y sugerencias.

## [1.0.9] - 2026-07-27

LyraFlow mejora la detección del tema oscuro nativo en tiempo real y rediseña el selector de apariencia con estética Material 3 Expressive:
- **Detección Dinámica de Modo Oscuro Nativo**: Integración directa con el Registro del Sistema Operativo en tiempo real para alternar al modo oscuro de forma instantánea sin necesidad de reiniciar la aplicación al cambiar las preferencias del sistema.
- **Rediseño del Selector de Apariencia (Pill Container)**: Reemplazo de los selectores tradicionales por una barra de navegación segmentada con bordes suaves (*Material 3 Expressive*) e iconos ilustrativos (Automático, Claro, Oscuro).
- **Actualización de Reglas y Estándares del Sistema**: Consolidación del marco de trabajo y guía de desarrollo de interfaz multiplataforma.

## [1.0.8] - 2026-07-25

LyraFlow adopta la interfaz Material Expressive, suma la sección oficial "Acerca de" con modalidades de apoyo, comprobación de actualizaciones desde GitHub Releases y feedback transparente:
- **Badge y Diálogo "Acerca de la Aplicación"**: Nueva ventana con información de versión, autoría (`biglexj`), licencia MIT y enlaces de apoyo directo (`https://www.biglexj.com/donaciones`), Buy Me a Coffee y GitHub.
- **Auto-Actualizador desde GitHub Releases**: Sistema de comprobación silenciosa al iniciar la aplicación y verificación manual con descarga o redirección a releases de GitHub.
- **Sanitización de Changelogs**: Limpieza automática de Markdown crudo (`sanitizeMarkdown()`) para mostrar notas de versión comprensibles y sin código/formato roto en el `UpdateBanner`.
- **Toast Global "Estás al día"**: Notificación flotante no intrusiva con animación `AnimatedVisibility` (fade + slide) que se auto-descarta a los 4 segundos al verificar manualmente sin nuevas versiones disponibles.
- **Material Expressive UI**: Implementación del nuevo lenguaje de diseño M3 Expressive con paleta de colores vibrantes (`#7F52FF`), geometrías suaves (`16.dp`–`36.dp`) y micro-animaciones fluidas.
- **Reintentos Automáticos de Transcripción**: Sistema de auto-recuperación transparente que ejecuta un máximo de 2 intentos en caso de fallos temporales de red o de la API de transcripción.
- **Preservación Multilingüe y CJK**: Refuerzo de las instrucciones prompt para conservar de forma íntegra caracteres CJK (chino, japonés), símbolos y uniones de texto sin traducir ni omitir fragmentos.

## [1.0.7] - 2026-07-24

LyraFlow amplía la configuración de proveedores y facilita el cambio de modelo desde la pantalla principal:
- **Selector de modelos en Inicio**: la tarjeta del proveedor abre el modal de API cuando falta la clave y el selector de modelos cuando ya está configurada.
- **Proveedores multimodales extensibles**: Gemini y OpenAI/compatible comparten una configuración editable para conectar APIs, gateways y modelos compatibles con audio.
- **Claves y preferencias por proveedor**: cada proveedor conserva su clave, endpoint y modelo sin sobrescribir la configuración de los demás.
- **Mantenimiento**: se retiró el archivo local de instrucciones del agente y se reforzó la cobertura de pruebas de preferencias y transcripción.

## [1.0.6] - 2026-07-20

LyraFlow añade planes de contingencia para mejorar la robustez frente a errores de la API en la nube (Gemini) y doble pulsación accidental del atajo de teclado:
- **Planes de Contingencia ante Fallos**: El audio grabado se mantiene en memoria cuando ocurre un error en la nube (como timeouts). Se presentan dos botones en la UI para reintentar transcribir usando Gemini o Whisper local (si está instalado).
- **Prevención de Interrupciones**: El atajo de teclado `Ctrl + Espacio` se bloquea/ignora mientras se está procesando activamente la transcripción para evitar que se reinicie el dictado de forma accidental.
- **Adaptador de Whisper local**: Soporte completo para Whisper local en desktop mediante una implementación dedicada de `TranscriptionProvider`.
- **Proveedores multimodales extensibles**: Gemini usa el catálogo actualizado y LyraFlow incorpora un adaptador OpenAI-compatible configurable para OpenAI, gateways y modelos compatibles con `input_audio`, con claves separadas por proveedor.

## [1.0.5] - 2026-07-19

Una actualización centrada en optimizar el menú de la bandeja, dar sensibilidad al micrófono en el indicador flotante y refinar la visualización de los iconos:
- **Menú del Sistema Compacto y con Auto-Cierre**: Rediseñado al estilo nativo moderno con iconos vectoriales, soporte de temas claro/oscuro de Windows, atajos ESC/Space y cierre automático al hacer clic fuera de la ventana.
- **Visualizador de Onda Reactivo**: El visualizador flotante ahora responde dinámicamente a la amplitud/volumen real del micrófono (onda calmada en silencio, animada al hablar).
- **Iconos Transparentes**: Restauración del fondo transparente del icono en la bandeja de sistema y la barra de título de la aplicación.

## [1.0.4] - 2026-07-18

LyraFlow incorpora un indicador flotante transparente para distinguir cuándo está listo, escuchando o transcribiendo, y recupera el foco de la última aplicación externa antes de insertar el resultado. También permite iniciar con Windows minimizado, elegir entre Tiny, Base, Small, Medium y Large para Whisper local, y conservar la clave de Gemini cifrada para el usuario actual.

La ventana principal gana espacio a 1210 × 870 dp; su icono de apariencia alterna entre sistema, sol y luna, y los estados hover respetan los bordes redondeados.

## [1.0.3] - 2026-07-16

La clave de Gemini ahora se conserva cifrada para el usuario actual de Windows y deja de perderse al salir. El menú de bandeja adopta la identidad turquesa de LyraFlow, con estados hover y esquinas suavemente redondeadas.

## [1.0.2] - 2026-07-16

La X vuelve a ocultar LyraFlow en la bandeja del sistema en lugar de terminar el proceso. El atajo global continúa disponible sin ocupar espacio en la barra de tareas, y el menú del icono permite restaurar la ventana o salir completamente.

## [1.0.1] - 2026-07-16

LyraFlow migra oficialmente a Kotlin Multiplatform con una interfaz Material 3 Expressive, temas claro/oscuro, dictado mediante hotkey, telemetría visible del micrófono y transcripción contextual con Gemini. La implementación heredada WPF fue retirada.

La distribución oficial de Windows incluye instaladores EXE, MSI y MSIX firmados, todos generados desde una misma versión y acompañados por hashes SHA-256. El builder valida, etiqueta, sincroniza y publica automáticamente la release en GitHub.

El atajo predeterminado es `Ctrl + Espacio`. Puede grabarse otra combinación de 2 o 3 teclas desde Ajustes; el cambio se guarda y se aplica inmediatamente.

## [1.0.0] - 2026-03-26

### ✨ Nuevas Características
- **Inicio Automático con Windows**: Ya puedes configurar LyraFlow para que inicie junto al sistema. Arranca minimizado en el *system tray* para una experiencia fluida.
- **Inyección Inteligente (Anti-AutoSend)**: Se implementó un nuevo sistema de inyección que utiliza `Shift + Enter` para los saltos de línea. Esto permite enviar párrafos completos y listas a aplicaciones de chat sin que el mensaje se envíe solo.
- **Reorganización de Ajustes**: El panel de ajustes ha sido rediseñado. La sección **GENERAL** ahora está al inicio para un acceso rápido al *Auto-start* y al *Atajo Global*.
- **Refinamiento de Contexto AI**: Se actualizó el formato de `context.md` para ser más robusto, permitiendo definir Tareas, Contexto, Formato y Restricciones de forma más clara para Gemini.

### 🛠️ Mejoras y Correcciones
- **Whisper Background Loading**: La inicialización de modelos Whisper ahora ocurre en un hilo secundario, eliminando bloqueos en la UI al cargar modelos pesados.
- **Gestión de Modelos**: Corregido el bug de descarga para ser insensible a mayúsculas/minúsculas en el nombre de los modelos.
- **Estabilidad de UI**: Corregidos errores de sintaxis en el `StatusOverlay` y eliminadas llaves duplicadas.
- **Logging**: Mejorado el sistema de logs con perfiles de rendimiento detallados.

---
*LyraFlow v1.1.0 — Transcripción sin fricción, a la velocidad de tu voz.*
