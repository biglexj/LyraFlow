---
trigger: always_on
---

# Estructura de LyraFlow

Este mapa complementa [Base para Aplicaciones de Escritorio Rust + GPUI](../../../Docs/stacks/rust/gpui-desktop-baseline.md) y la [organización de proyectos de Core](../../../Docs/global/architecture/project-structure.md).

| Ruta | Responsabilidad |
| --- | --- |
| `src/main.rs` | Entrada delgada de escritorio, montaje raíz `Render` y arranque GPUI. |
| `src/features/` | Captura de audio (`audio.rs`), coordinador de dictado, historial, proveedores IA/Whisper (`providers/`), escáner y actualizador (`updates.rs`). |
| `src/platform/` | Preferencias (`preferences.rs`), credenciales DPAPI (`secrets.rs`), APIs Win32 (`win.rs`), bandeja (`tray.rs`), instancia única (`single_instance.rs`), indicador flotante (`dictation_overlay.rs`) y captura modal (`modal_backdrop.rs`). |
| `src/ui/` | Estado y acciones (`app.rs`), tema Aurora/Clásico (`theme.rs`), navegación (`nav.rs`), vistas (`home.rs`, `history_view.rs`), `settings/` y `dialogs/`. |
| `assets/`, `packaging/`, `scripts/`, `Docs/`, `process/` | Tokens e iconos, instalador Inno Setup, tareas Mise (`dev`, `build`, `check`, `test`, `release`, `publish`) y contratos locales. |
