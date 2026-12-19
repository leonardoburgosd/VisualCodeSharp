# Especificación 007 — Compatibilidad de fuentes de iconos y texto en Windows 10

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** tema visual (`crates/app/src/theme.rs`) y arranque de la app

## 1. Contexto y problema

La app registra fuentes del sistema Windows en `theme::configure`. Para los
iconos usa la familia personalizada `segoe-fluent-icons` cargando
`%WINDIR%\Fonts\SegoeIcons.ttf` (Segoe Fluent Icons), que solo existe en
Windows 11. En Windows 10 el archivo de iconos instalado es `segmdl2.ttf`
(Segoe MDL2 Assets); al no encontrarse `SegoeIcons.ttf`, la familia no se
registra y egui entra en pánico al primer uso:

```
FontFamily::Name("segoe-fluent-icons") is not bound to any fonts
```

Algo equivalente ocurre con la familia `segoe-ui-semibold` si falta
`seguisb.ttf`. En este equipo (Windows 10 22H2) la app no arranca sin ese
archivo, aunque el código compila y las pruebas pasan.

## 2. Objetivos y no objetivos

### Objetivos

- Arrancar la app en Windows 10 sin pánico aunque no exista
  `SegoeIcons.ttf`.
- Usar `SegoeIcons.ttf` si está disponible y, si no, `segmdl2.ttf` bajo la
  misma familia `segoe-fluent-icons` (los códigos de icono comunes coinciden).
- Garantizar que las familias personalizadas `segoe-fluent-icons` y
  `segoe-ui-semibold` siempre estén enlazadas a alguna fuente, con las fuentes
  proporcionales de egui como último recurso.
- Mantener el aspecto y los iconos en Windows 11 sin cambios.

### Fuera de alcance

- Dibujar iconos vectoriales nuevos para reemplazar glifos ausentes en
  Segoe MDL2 Assets.
- Temas claros, fuentes configurables o descarga de fuentes.
- Cambiar la paleta, la disposición o la barra de título personalizada.

## 3. Historias de usuario

- **US-1:** Como usuario de Windows 10 quiero que la app arranque y muestre la
  interfaz con sus iconos sin cerrarse por una fuente ausente.
- **US-2:** Como usuario de Windows 11 quiero seguir viendo Segoe Fluent Icons
  exactamente como hasta ahora.

## 4. Requisitos funcionales

### FR-001 — Fallback de la fuente de iconos

- `theme::configure` busca primero `%WINDIR%\Fonts\SegoeIcons.ttf` y, si no
  existe, `%WINDIR%\Fonts\segmdl2.ttf`.
- La fuente encontrada se registra bajo la familia `segoe-fluent-icons` con el
  nombre interno `segoe-fluent-icons`.
- Si no existe ninguna de las dos, la familia `segoe-fluent-icons` se enlaza a
  la lista de fuentes proporcionales por defecto de egui; nunca queda sin
  enlazar ni vacía.

### FR-002 — Fallback de la fuente seminegrita

- Si existe `%WINDIR%\Fonts\seguisb.ttf`, se registra como hasta ahora bajo
  `segoe-ui-semibold`.
- Si falta, la familia `segoe-ui-semibold` se enlaza a las fuentes
  proporcionales por defecto de egui en lugar de faltar o quedar vacía.

### FR-003 — Resto de fuentes sin cambios

- `segoeui.ttf` y `consola.ttf` siguen insertándose al inicio de las familias
  `Proportional` y `Monospace` respectivamente; si faltan, se mantienen las
  fuentes por defecto de egui.
- No se añaden dependencias ni recursos nuevos.

### FR-004 — Documentación y pruebas

- Se añaden pruebas unitarias de que las familias personalizadas quedan
  enlazadas con y sin datos de fuente.
- `README.md` indica la compatibilidad de iconos entre Windows 10 y Windows 11.
- `specs/README.md` incluye esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas.
- Sin trabajo adicional por frame: la configuración de fuentes ocurre una vez.
- Los textos visibles siguen en español.

## 6. Casos límite y manejo de errores

- Windows 10 sin `SegoeIcons.ttf` y con `segmdl2.ttf`: los iconos se dibujan con
  Segoe MDL2 Assets; si algún glifo moderno no existe, se muestra el glifo de
  reemplazo de la fuente sin pánico.
- Windows sin ninguna fuente de iconos: los iconos usan la fuente proporcional
  de reemplazo y la app sigue operativa.
- `WINDIR` ausente: se usa `C:\Windows` como hasta ahora.
- Archivo de fuente ilegible o ausente: se trata como no disponible.
- Windows 11 con `SegoeIcons.ttf`: comportamiento idéntico al anterior.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde, incluidas las pruebas nuevas de familias.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** En este equipo Windows 10 (sin `SegoeIcons.ttf`), ejecutar
  `target\debug\visualcodesharp.exe` con el entorno normal arranca sin pánico,
  muestra la ventana de inicio con iconos y textos, y abrir un proyecto muestra
  el IDE con iconos en menús, barra de herramientas y explorador.
- **AC-004:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
