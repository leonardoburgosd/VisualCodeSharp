# Plan 052 — Pestañas en el panel Explorador: Explorador y Chat con IA

## Enfoque técnico

### Barra de pestañas inferior

- Añadir al estado del panel (`ExplorerState` o un `SidePanelState` en
  `app.rs`) el campo `active_tab: PanelTab { Explorer, Chat }`, con
  `Explorer` por defecto.
- Dibujar la barra al final del panel con un `TopBottomPanel` interior o una
  franja `allocate_exact_size` de ~26 px fijada al fondo del panel rectangular
  que ocupa el `SidePanel::right("vcs_explorer")`; cada pestaña usa un ancho
  proporcional con mínimo de ~20 px y `ellipsize` (ya existente en
  `explorer.rs`) para la etiqueta, con tooltip del nombre completo.
- La barra tiene prioridad de espacio sobre el contenido: el contenido se
  dibuja en el rectángulo restante y la barra queda siempre visible.
- En `explorer.rs`, separar el contenido actual en `show_explorer_content` y
  añadir `show_tabs`; en `app.rs`, según la pestaña activa, mostrar el
  Explorador o el nuevo módulo `chat`.

### Pestaña Chat e integración de IA

- Crear `crates/app/src/chat.rs` con `ChatState` (mensajes, borrador,
  estado de envío/cancelación, proveedor/modelo y clave) y `show_chat(...)`,
  con entrada multilínea y envío con Enter/Shift+Enter.
- Crear un cliente de IA en un módulo/crate separado (`crates/ai` o
  `crates/app/src/ai.rs`) que hable con la API compatible con OpenAI mediante
  `reqwest`/HTTP existente o `std::net` si se evita dependencia; las peticiones
  corren en un hilo/worker con canal de eventos y cancelación, igual que el
  `runner` y el `Sidecar`, para no bloquear la UI.
- Herramientas de la IA (tool calling) implementadas como funciones que
  devuelven acciones estructuradas: leer archivo, listar árbol, crear
  archivo/carpeta, editar archivo (diff propuesto), compilar, probar y
  mostrar diagnósticos. Las propuestas de edición se presentan como tarjeta
  con diff y botones «Aplicar»/«Descartar»; al aplicar se usan las
  operaciones de `vcs-core`/`Document` para conservar undo/redo.
- Compilación y pruebas se delegan a los métodos existentes de `App`
  (`start_build`, `run_tests`, runner) para reutilizar streaming y paneles.
- La configuración de proveedor/modelo/clave se guarda fuera del proyecto
  (configuración de usuario) con variable de entorno como alternativa; los
  errores de red/clave se muestran como mensaje del chat en español.
- Añadir pruebas unitarias para el recorte de pestañas, el cambio de pestaña
  y el parseo de las acciones propuestas por la IA.

## Dependencias

- Valorar si el cliente HTTP necesita una dependencia nueva; justificarla en
  este plan antes de añadirla (por ejemplo `ureq` síncrono y ligero frente a
  `reqwest`). No añadir nada hasta implementar.
