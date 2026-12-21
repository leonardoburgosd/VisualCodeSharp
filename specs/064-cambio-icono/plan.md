# Plan técnico 064 — Nuevo icono de la aplicación en todas sus variantes

- **Especificación:** `specs/064-cambio-icono/spec.md`
- **Estado:** Verificada

## 1. Enfoque

- Convertir la imagen adjunta (WebP con canal alfa) a PNG con `ffmpeg`.
- Medir el cuadro opaco: `x` de 181 a 842 (662 px) e `y` de 181 a 843 (663 px).
- Recortar ese rectángulo, centrarlo en un cuadrado de 663×663 y escalar con
  interpolación bicúbica de alta calidad a 256×256 y 512×512 con
  `System.Drawing` de PowerShell (sin dependencias nuevas).
- Generar `icon.ico` multi-tamaño con marcos PNG incrustados en un contenedor
  ICO escrito a mano (formato de la spec 053).
- Copiar el resultado a todos los recursos usados por la app y los instaladores.

## 2. Decisiones

| Decisión | Alternativa | Motivo |
|---|---|---|
| Recorte a 663×663 con fondo transparente | Mantener el borde con sombra | El usuario pide límites ajustados solo al cuadro blanco |
| `launch_logo.png` igual al icono nuevo | Trazo morado sin fondo | El icono nuevo ya incluye su cuadro blanco; se usa tal cual en la interfaz oscura |
| Versión `0.7.0` | Mantener `0.6.0` | Cambian los binarios y los artefactos de actualización |

## 3. Cambios

- `icon.png`: icono nuevo a 512×512.
- `crates/app/assets/icon.png`, `launch_logo.png`: icono nuevo a 256×256.
- `crates/app/assets/icon.ico`, `installers/windows/icon.ico`: ICO de 7 tamaños.
- `crates/app/src/main.rs`, `app.rs`, `launch.rs`: comentarios del logotipo.
- `Cargo.toml`: versión `0.7.0`.
- `README.md`, `specs/README.md`, `specs/064-cambio-icono/`.
