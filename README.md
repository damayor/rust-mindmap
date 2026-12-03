# Rust Mapa (PWA)

App instalable para repasar teoría de Rust cada día: mapa mental, glosario, quiz y predicción de código. Proyecto hermano de `../CppMindMap` y con el mismo patrón: JavaScript vanilla, sin build, publicada en GitHub Pages.

> Estado: carpeta recién creada. Falta colocar el HTML de claude.ai en `reference/rust-mapa.html` (ver abajo).

## Primeros pasos

1. Guarda el HTML generado en claude.ai como `reference/rust-mapa.html`.
2. Pídele a Claude Code que lo parta en `index.html`, `styles.css`, `src/data.js` y `src/app.js` sin cambiar contenido (tarea A1 de [TASKS.md](TASKS.md)).
3. Copia el patrón de PWA de `../CppMindMap` (racha, meta diaria, ajustes, `sw.js`, manifest).

## Estructura prevista

| Ruta | Qué es |
|---|---|
| `reference/` | HTML original de claude.ai, solo lectura |
| `index.html`, `styles.css` | Shell, pestañas y tema |
| `src/` | Datos y lógica (`data.js`, `app.js`, `streak.js`, ...) |
| `tests/` | Tests con `node --test` |
| `icons/` | Íconos de la PWA (cambiar los de C++ por unos de Rust) |
| `docs/` | Notas, p. ej. `rust-notes.md` |
| `sw.js`, `manifest.webmanifest` | Offline e instalación |

## Correr en local

```bash
python3 -m http.server 8000   # abre http://localhost:8000
node --test                   # tests (Node 20+)
```

## Publicar

GitHub Pages desde `main`, carpeta raíz. Sube `CACHE_VERSION` en `sw.js` en cada release.

## Después

Reescritura opcional en Rust + Leptos + Trunk (Fase B en [TASKS.md](TASKS.md)).
