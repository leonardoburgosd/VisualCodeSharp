# Plan técnico 067 — Nuevo diseño de la barra inferior

- **Especificación:** `specs/067-diseno-barra-inferior/spec.md`
- **Estado:** Verificada

## Enfoque

- `show_status_bar`: calcula `busy` con el estado de carga, `pending`, trabajos
  activos del runner, auditoría, comprobación de .NET y arranque del sidecar.
  El texto es el estado actual si hay trabajo y «Listo» si no. Se dibuja el
  icono de la app extraído de `self.app_icon` y, a la derecha, solo el bloque
  de Git con la rama o los dos enlaces.
- `status_link`: enlace dibujado a mano (icono, texto y flecha) con área
  clicable, cursor de mano y ayuda emergente.
- `show_bottom_panel`: quita contadores y botón de cerrar; las pestañas usan
  `bottom_tab_label` y un clic en la activa oculta el panel. Conserva el filtro
  y «Limpiar» de Salida.
- `show_bottom_tabs`: panel inferior plegado de 24 px con las dos pestañas; un
  clic abre el panel con esa vista.

## Cambios

- `crates/app/src/app.rs`: barra de estado, pestañas inferiores plegadas y
  ayudas `status_link` y `bottom_tab_label`.
- `Cargo.toml`: versión `0.10.0`.
- `specs/067-diseno-barra-inferior/`, `specs/README.md`, `README.md`.
