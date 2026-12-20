# Plan 035 — Crear proyecto desde el IDE sin cerrar el actual

## Enfoque técnico

- `launch::show_create_dialog` pasa a ser `pub` para mostrarlo directamente en
  la vista IDE.
- `UiAction::NewProject` ya no hace `self.view = View::Launch`; solo abre el
  modal (`self.launch.open_create_dialog()`).
- En el bucle de la vista IDE (`app.rs`) se dibuja el modal si
  `launch.create_open`; su acción `CreateProject` se atiende con
  `start_project_create(request, true)`.
- `ProjectCreateChain` añade `open_in_new_instance: bool`. En
  `start_project_create` no se cambia de vista ni se abre el panel Salida si es
  `true`. En la etapa final, en lugar de `open_workspace`, se lanza
  `std::env::current_exe()` con el `target` (solución o `.csproj`) como
  argumento; el proyecto actual no se toca.
- Desde la ventana de inicio, `start_project_create(request, false)` mantiene el
  flujo de siempre.
