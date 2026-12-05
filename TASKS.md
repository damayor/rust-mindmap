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
- [x] B2. Datos en `data/*.json` + `model.rs` con serde + tests de integridad.
- [x] B3. Estado, i18n y `storage.rs` con `localStorage` versionado. *(falta probar guardar/recargar en el navegador)*
- [x] BP. PWA instalable: `manifest.webmanifest`, íconos 192/512, `sw.js` con `CACHE_VERSION` (nombres con hash de Trunk), líneas `copy-file` en `index.html`, rutas relativas. *(falta probar offline en el navegador e instalar en Android: B7)*
- [x] B4. Pestañas, glosario, quiz, código. *(las pestañas Mapa, C++ a Rust y Ruta siguen con "Próximamente": Mapa va en B5; C++ a Rust y Ruta no tienen tarea todavía)*
- [ ] B5. Mapa SVG con layout como función pura.
- [ ] B6. Paridad con la versión JS, clippy estricto, tamaño del wasm.
- [ ] B7. Despliegue con `--public-url` y CI.

## Bitácora

| Fecha | Tarea | Notas y aprendizajes |
|---|---|---|
| 2026-12-05 | B4 (sintaxis, cierre) | `src/highlight.rs`: resaltador a mano sin `regex` (`tokenize` devuelve `(Kind, &str)`, trozos del texto original con lifetime `'a`, sin copiar). Verificado contra las regex del original en los 32 snippets y sus versiones C++: salida idéntica (836 líneas, `diff` vacío). `filter_snippets` puro en `model.rs` + test. `src/syntax_view.rs`: búsqueda, grupos, interruptor de C++ (`progress.cpp`, ya guardado), botón Copiar con "Copiado" 1,2 s (`set_timeout`), nota final. CSS de sintaxis copiado del original. Features nuevas de `web-sys`: `Navigator` y `Clipboard` (compiló sin `web_sys_unstable_apis`). 39 tests. Wasm release: 727 KB. Aprendido: `&str` con lifetime en tokens, `char_indices`/`skip`, `is_none_or`, `impl IntoView + use<>`, clippy `if_same_then_else`, `unused_assignments`. |
| 2026-12-05 | B4 (quiz) | `src/quiz.rs` puro (8 tests, 31 en total): `Rng` xorshift propio, `Pool`, `Settings`, `build_questions` (prioritarios pesan 3, distractores de la misma categoría primero), `mask_definition` sin regex, `Session` (puntaje, racha, fallados). Las preguntas guardan índices (`usize`) a las entradas, no copias. `src/quiz_view.rs`: pantallas de ajustes, pregunta y resultado, atajos 1-4/Enter con `window_event_listener`. Se copió el CSS del quiz que faltaba en `styles.css`. `Progress::add_prio` para "priorizar fallados". `GlossaryView` ahora recibe `StoredValue<Glossary>` compartido. Sin dependencias nuevas: features `Performance` y `KeyboardEvent` de `web-sys` (semilla del Rng con `performance.now()`). Wasm release: 611 KB (antes 465 KB). Aprendido: índices en vez de referencias para evitar lifetimes, `let ... else`, `fold`, `repeat_n`, closures `Copy` que capturan señales, or-patterns `(Err(e), _) \| (_, Err(e))`. |
| 2026-12-05 | B4 (pestañas) | `src/tabs.rs`: `enum Tab` con las 6 pestañas, `Tab::ALL` y `is_implemented` (2 tests, 23 en total). `Ui::tab(Tab)` en `i18n.rs` con `match` exhaustivo. `main.rs`: señal `tab`, barra generada con `.map().collect_view()`; las vistas siguen montadas y se ocultan con `hidden`, así el glosario conserva búsqueda y filtros. Las pestañas sin vista muestran "Próximamente" (texto nuevo, no está en el original). Los estados del glosario ya venían de B3. Aprendido: `enum` como union de TS, `match` exhaustivo, `matches!`, `const` en `impl`, `Copy` para pasar el enum por valor. |
| 2026-12-04 | BP | `Trunk.toml` con `public_url = "./"` (rutas relativas, sirve en subpath). `manifest.webmanifest`, íconos propios (R naranja sobre fondo oscuro: 192, 512, maskable 512, apple-touch 180, generados con PIL), `sw.js` y `index.html` con `copy-file`/`copy-dir`. Como Trunk pone hash a los `.js`/`.wasm`/`.css`, el `sw.js` no los lista a mano: en `install` lee `index.html` y extrae los `./nombre.ext`. Estrategia: páginas red primero (para ver versiones nuevas), resto caché primero. Registro del SW omitido en `localhost` (salvo `?sw=1`) para no cachear en desarrollo. Release: wasm de 465 KB. Aprendido: un service worker solo se actualiza si `sw.js` cambia byte a byte, por eso hay que subir `CACHE_VERSION` en cada release. |
| 2026-12-04 | B3 | `src/storage.rs`: `Progress` (lang, done, prio, weeks, cpp) con la misma clave `rustmap.v1` y forma JSON que la versión JS; `from_saved` nunca falla (datos ausentes o corruptos dan el valor por defecto); `toggle_prio`/`toggle_done` mutuamente excluyentes; `Status` + `matches`. `load`/`save` son lo único que toca `localStorage`. Un `RwSignal<Progress>` en `App` + `Effect` que guarda en cada cambio. Glosario con botones ★/✓, filtro de estado y prioritarios primero. 7 tests nuevos (21 en total). Dependencia nueva: `web-sys` solo para activar la feature `Storage` (ya estaba en el árbol por Leptos). Aprendido: `#[serde(default)]`, `BTreeSet`, `RwSignal`/`Signal::derive`/`Effect`, `StoredValue` para que los closures sean `Copy` (error E0382: un closure que captura un `String` se mueve al primer uso), features de `web-sys`. |
| 2026-12-04 | B2 (completa) | `skills`, `syntax`, `bridge`, `route` y `ui` en `data/*.json` (24 skills, 32 snippets, 38 filas, 16 recursos, 6 semanas, 94 textos por idioma), extraídos con un script de Node que evalúa los datos del HTML (solo reestructura, texto idéntico). Structs en `model.rs` y 5 tests de integridad nuevos (14 en total): referencias cruzadas (skill→categoría, skill→término del glosario, semana→skill/recurso) y mismas claves en ES/EN. Las skills 3, 5 y 15 no tienen "Para ti" en el original: `Option<Localized>`. `chk` null/file/main pasó a `Option<CheckMode>`. Aprendido: `Option` con `#[serde(default)]`, enum con `rename_all`, función genérica con `DeserializeOwned`. |
| 2026-12-03 | B4 (glosario, parcial) | Primera vista en el navegador: `src/glossary.rs` (búsqueda + filtro de categoría + cartas), `src/i18n.rs` (ES/EN), `styles.css` copiado del original, `filter_entries` pura con 4 tests (9 en total). Aún sin estados pendiente/prioritario/archivado ni `localStorage` (B3). Aprendido: `enum`, `Option`, lifetimes, slices, señales y `StoredValue`. |
| 2026-12-03 | B2 (glosario) | `data/glossary.json` (9 categorías, 220 términos) extraído del HTML con un script de Node (solo copia, sin cambiar texto). `src/model.rs` con `Glossary::from_json`, 5 tests de integridad. Aprendido: `derive(Deserialize)`, `Result`, `include_str!`, `#[cfg(test)]`. Faltan SKILLS, SYNTAX, BRIDGE, ROUTE, UI. |
| 2026-12-03 | B1 | Decisión: se salta la Fase A, directo a Rust. Leptos 0.8.23 estable (0.9 solo rc), edición 2024, Trunk 0.22.2. Hola mundo con `signal` compila (fmt, clippy, test, trunk build). HTML original copiado a `reference/rust-mapa.html`. |
| 2026-12-02 | Setup | Carpeta creada. La versión JS de C++ ya está en Pages. |
