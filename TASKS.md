# TASKS.md

Notas de herramientas: ver `docs/herramientas-y-conceptos.md`.

Reglas: una tarea a la vez, en orden. Al terminar, marca `[x]` y anota en la bitácora qué se hizo y qué se aprendió. No pases de fase sin confirmar con David.

## Fase A. PWA en JS vanilla (patrón de `../CppMindMap`)

- [ ] A0. Colocar el HTML de claude.ai en `reference/rust-mapa.html` y documentar en `docs/analisis.md`: pestañas, estructuras de datos, claves de `localStorage`, dependencias externas, tamaño.
- [ ] A1. Partir el HTML en `index.html`, `styles.css`, `src/data.js`, `src/app.js` sin cambiar contenido.
- [ ] A2. Verificar los ejercicios de código y definiciones con `rustc` / docs.rs; listar errores en `docs/revision-contenido.md` y corregirlos con aviso.
- [ ] A3. Racha y meta diaria (`src/streak.js` + test), pestaña Hoy, copiando de `../CppMindMap`.
- [ ] A4. Pestaña Ajustes: recordatorios, instalar, exportar/importar progreso. Clave `rustmap.v1`.
- [ ] A5. `manifest.webmanifest`, íconos propios de Rust y `sw.js` offline con `CACHE_VERSION`.
- [ ] A6. Publicar en GitHub Pages y probar la instalación en el celular.
- [ ] A7. (Opcional) Recordatorio push con Cloudflare Worker, como `deu-fehlerfrei/worker/push`.

## Fase B. Reescritura en Rust + Leptos (opcional)

Aquí es donde se practica Rust de verdad. Detalle al llegar; esquema:

- [x] B1. Toolchain y `cargo new` con Leptos CSR + Trunk (revisar versión en docs.rs).
- [ ] B2. Datos en `data/*.json` + `model.rs` con serde + tests de integridad.
- [ ] B3. Estado, i18n y `storage.rs` con `localStorage` versionado.
- [ ] B4. Pestañas, glosario, quiz, código.
- [ ] B5. Mapa SVG con layout como función pura.
- [ ] B6. Paridad con la versión JS, clippy estricto, tamaño del wasm.
- [ ] B7. Despliegue con `--public-url` y CI.

## Bitácora

| Fecha | Tarea | Notas y aprendizajes |
|---|---|---|
| 2026-12-03 | B4 (glosario, parcial) | Primera vista en el navegador: `src/glossary.rs` (búsqueda + filtro de categoría + cartas), `src/i18n.rs` (ES/EN), `styles.css` copiado del original, `filter_entries` pura con 4 tests (9 en total). Aún sin estados pendiente/prioritario/archivado ni `localStorage` (B3). Aprendido: `enum`, `Option`, lifetimes, slices, señales y `StoredValue`. |
| 2026-12-03 | B2 (glosario) | `data/glossary.json` (9 categorías, 220 términos) extraído del HTML con un script de Node (solo copia, sin cambiar texto). `src/model.rs` con `Glossary::from_json`, 5 tests de integridad. Aprendido: `derive(Deserialize)`, `Result`, `include_str!`, `#[cfg(test)]`. Faltan SKILLS, SYNTAX, BRIDGE, ROUTE, UI. |
| 2026-12-03 | B1 | Decisión: se salta la Fase A, directo a Rust. Leptos 0.8.23 estable (0.9 solo rc), edición 2024, Trunk 0.22.2. Hola mundo con `signal` compila (fmt, clippy, test, trunk build). HTML original copiado a `reference/rust-mapa.html`. |
| 2026-12-02 | Setup | Carpeta creada. La versión JS de C++ ya está en Pages. |
