# CLAUDE.md

Proyecto: **Rust Mapa**, app de repaso de teoría de Rust (mapa mental, glosario, quiz y predicción de código). Hermana de `../CppMindMap` (C++), que ya está publicada en GitHub Pages como PWA en JavaScript vanilla. Este proyecto parte del HTML de Rust generado en claude.ai y sigue el mismo camino.

## Contexto de la persona (importante)

- David es ingeniero de software con experiencia en frontend, React, TypeScript, Three.js y WebAssembly (C++ con Emscripten). Conoce C++ y JS muy bien.
- **Está aprendiendo Rust.** El objetivo principal es aprender, no solo terminar:
  - Explica brevemente el porqué de cada concepto nuevo de Rust (ownership, borrowing, lifetimes, traits, enums, `Option`/`Result`) y relaciónalo con C++ o TypeScript cuando ayude.
  - Cuando haya un error del compilador, explica qué dice y por qué ocurre antes de arreglarlo.
  - Si hay varias formas de hacer algo, muestra la idiomática y menciona la alternativa en una línea.
- Idioma de la conversación: español colombiano (registro bogotano, no argentino). Código, nombres de variables, commits y comentarios técnicos en inglés.

## Estado y fases

1. **Fase A (ahora): PWA en JS vanilla**, sin build ni `package.json`. Se parte `reference/rust-mapa.html` en `index.html`, `styles.css`, `src/data.js`, `src/app.js`, y se le agregan racha, meta diaria, ajustes y service worker, copiando el patrón de `../CppMindMap`.
2. **Fase B (opcional, después): reescritura en Rust + Leptos (CSR) + Trunk**, compilada a WebAssembly. Aquí sí se aplican las reglas de Rust de abajo. Ver `TASKS.md`.

No avances de fase sin confirmar con David.

## Fidelidad al original

- `reference/rust-mapa.html` (hecho en claude.ai) define contenido, comportamiento y aspecto. **Léelo antes de planear.** Es solo lectura.
- No inventes contenido nuevo ni borres el existente sin avisar. Si algo es ambiguo, pregunta.
- Al partir el HTML, no cambies contenido: solo mueve código a archivos.
- Verifica los datos técnicos de Rust (sintaxis, salida de los ejercicios de código) con `rustc` o docs.rs antes de darlos por buenos; el contenido generado por IA puede tener errores.

## Reglas para la Fase A (JS vanilla)

- Sin dependencias ni bundler. Rutas relativas (funciona en subpath de Pages).
- Lógica pura (racha, puntaje, filtros) en módulos aparte, con tests de `node --test` en `tests/`.
- `localStorage` siempre con `try/catch` y clave versionada, por ejemplo `rustmap.v1`.
- Al publicar una versión: sube `CACHE_VERSION` en `sw.js` y agrega archivos nuevos a `ASSETS`.

## Reglas para la Fase B (Rust + Leptos)

- Rust estable, edición 2024. Verifica con `rustc --version`.
- Leptos CSR (`features = ["csr"]`). **Revisa la versión en `Cargo.lock` y su documentación en docs.rs antes de escribir código**: la API cambia entre versiones.
- Separa la lógica pura de los componentes, en funciones que se prueben con `cargo test` sin navegador.
- Nada de `unwrap()` ni `expect()` en código de la app, salvo tests o con comentario que justifique. Usa `Result`, `Option` y `?`.
- Prefiere iteradores a bucles con índices, `&str` en parámetros, y evita `clone()` innecesarios.
- No instales dependencias nuevas sin explicar para qué sirven y ofrecer la alternativa de no usarlas.
- Antes de dar una tarea por terminada: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `trunk build`.

## Reglas de trabajo con Claude Code

- Lee `TASKS.md` al empezar. Una tarea a la vez; márcala `[x]` y anota en la bitácora qué se hizo y qué se aprendió.
- No reescribas grandes bloques de golpe. Deja que David escriba o revise cuando lo pida.
- No toques `reference/`. No hagas commits ni pushes salvo que David lo pida; mensajes cortos en inglés, en imperativo.
- Cuando David pida "explícame": concepto, ejemplo mínimo y comparación con C++ o TypeScript, sin clase larga.
- Si David aprende algo nuevo de Rust en el chat, ofrece guardarlo en `docs/rust-notes.md`.

## Despliegue

Sitio estático en GitHub Pages (igual que C++): Settings, Pages, "Deploy from a branch", `main`, `/ (root)`. Necesita HTTPS para instalarse en Android.
