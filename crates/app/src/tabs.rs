//! Cálculo de índices para la barra de pestañas de documentos.
//!
//! El vector de documentos mantiene las pestañas fijadas al principio y la
//! única pestaña de vista previa (si existe) al final.

/// Índice activo tras eliminar la pestaña `removed` de un vector que pasa a
/// tener `new_len` elementos.
pub fn active_after_remove(
    active: Option<usize>,
    removed: usize,
    new_len: usize,
) -> Option<usize> {
    match active {
        Some(a) if a == removed => {
            if new_len == 0 {
                None
            } else {
                Some(a.min(new_len - 1))
            }
        }
        Some(a) if a > removed => Some(a - 1),
        other => other,
    }
}

/// Índice activo tras mover la pestaña `moved` al inicio del vector.
pub fn active_after_move_to_front(active: Option<usize>, moved: usize) -> Option<usize> {
    match active {
        Some(a) if a == moved => Some(0),
        Some(a) if a < moved => Some(a + 1),
        other => other,
    }
}

/// Posición donde insertar una pestaña fijada nueva.
///
/// Si `to_front` es verdadero se inserta en el extremo izquierdo. En caso
/// contrario se inserta al final del grupo fijado, es decir, justo antes de la
/// vista previa si existe (`preview_index`) o al final del vector.
pub fn pinned_insert_index(
    len: usize,
    preview_index: Option<usize>,
    to_front: bool,
) -> usize {
    if to_front {
        0
    } else {
        preview_index.filter(|&index| index <= len).unwrap_or(len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_active_selects_adjacent_tab() {
        assert_eq!(active_after_remove(Some(1), 1, 2), Some(1));
        assert_eq!(active_after_remove(Some(2), 2, 2), Some(1));
        assert_eq!(active_after_remove(Some(0), 0, 0), None);
    }

    #[test]
    fn removing_before_active_shifts_index() {
        assert_eq!(active_after_remove(Some(2), 0, 2), Some(1));
        assert_eq!(active_after_remove(Some(1), 2, 2), Some(1));
        assert_eq!(active_after_remove(None, 0, 1), None);
    }

    #[test]
    fn moving_preview_to_front_updates_active() {
        assert_eq!(active_after_move_to_front(Some(2), 2), Some(0));
        assert_eq!(active_after_move_to_front(Some(0), 2), Some(1));
        assert_eq!(active_after_move_to_front(Some(1), 0), Some(1));
        assert_eq!(active_after_move_to_front(None, 0), None);
    }

    #[test]
    fn pinned_tab_is_inserted_before_preview_or_at_front() {
        assert_eq!(pinned_insert_index(3, Some(2), false), 2);
        assert_eq!(pinned_insert_index(3, None, false), 3);
        assert_eq!(pinned_insert_index(3, Some(2), true), 0);
        assert_eq!(pinned_insert_index(0, None, true), 0);
    }
}
