# Herramientas y conceptos de la Fase B

Se va llenando al avanzar. Cada entrada: para qué sirve, comparación con C++/TS y estado en el proyecto.

## Herramientas

| Herramienta | Para qué sirve | Equivalente conocido | Estado |
|---|---|---|---|
| **cargo** | Gestor de paquetes y build de Rust (`cargo add`, `build`, `test`) | `npm` + `cmake` juntos | En uso |
| **rustc** | Compilador de Rust | `g++` / `clang` | En uso (1.100.0) |
| **rustfmt** (`cargo fmt`) | Formatea el código con un estilo único | Prettier | En uso |
| **clippy** (`cargo clippy`) | Linter: detecta código no idiomático o sospechoso. Con `-D warnings` los avisos son errores | ESLint / clang-tidy | En uso |
| **Leptos** | Framework web en Rust: componentes + reactividad, compilado a WebAssembly. Con la feature `csr` (client-side rendering) todo corre en el navegador, sin servidor | React / SolidJS | En uso (0.8.23) |
| **Trunk** | Build tool para apps wasm: compila el crate a `.wasm`, genera el JS de enlace, procesa `index.html` y sirve con recarga en vivo (`trunk serve`) | Vite / webpack + Emscripten | En uso (0.22.2) |
| **wasm32-unknown-unknown** | Target de compilación: Rust a WebAssembly puro, sin sistema operativo | `emcc` apunta a wasm32-emscripten; este no necesita runtime de Emscripten | Instalado |
| **wasm-bindgen** | Puente entre Rust y JS: genera el JS que carga el `.wasm` y deja llamar al DOM desde Rust. Trunk lo descarga solo | Embind de Emscripten | Lo usa Trunk por debajo |
| **wasm-opt** (`data-wasm-opt="z"` en `index.html`) | Optimiza el `.wasm` final para que pese menos (`z` = tamaño mínimo) | `-Oz` de Emscripten | Configurado, solo aplica en `trunk build --release` |
| **serde** | Librería de (de)serialización: convierte structs de Rust a/desde formatos de datos. Se activa con `#[derive(Serialize, Deserialize)]` | Tipos de TypeScript + `JSON.parse` validado | Instalado (1.0.229, feature `derive`) |
| **serde_json** | Implementación de serde para JSON: `serde_json::from_str::<T>(texto)` | `JSON.parse` | Instalado (1.0.154) |

### Por qué serde (y la alternativa)

Los datos (glosario, habilidades, sintaxis) están hoy como arrays de JS dentro del HTML. En Rust cada dato debe tener un tipo concreto. Con serde se escribe el struct una vez y el JSON se lee solo, y si el JSON no encaja con el struct, da un `Err` (no un `undefined` en ejecución). Alternativa sin dependencias: escribir los datos como `const` o `static` en `.rs`. Es más verboso y sin JSON editable, pero no agrega nada al `.wasm`.

## Conceptos de Rust y Leptos vistos

| Concepto | Qué es | Ejemplo | Comparación |
|---|---|---|---|
| `#[component]` | Atributo que convierte una función en componente de Leptos | `fn App() -> impl IntoView` | Función componente de React |
| `impl IntoView` | "Devuelvo algún tipo que Leptos sabe renderizar", sin nombrarlo | retorno de `App` | Como `auto`/plantillas en C++, o `JSX.Element` |
| `view! { ... }` | Macro que convierte HTML-like en código Rust. Los textos van entre comillas | `<h1>"Rust Mapa"</h1>` | JSX |
| `signal(0)` | Estado reactivo: devuelve `(lector, escritor)` | `let (count, set_count) = signal(0);` | `useState`, pero sin re-renderizar el componente entero: solo se actualiza el nodo que lee la señal |
| `move \|_\| ...` | Closure que toma posesión (ownership) de lo que captura | `on:click=move \|_\| set_count.update(...)` | Lambda `[=]`/`[&]` de C++; `move` evita referencias colgantes |
| `use leptos::prelude::*` | Importa lo básico de Leptos de una vez | primera línea de `main.rs` | `import * as` |
| `mount_to_body` | Monta el componente raíz en `<body>` | `leptos::mount::mount_to_body(App)` | `createRoot(...).render(...)` |
| Edición 2024 | Versión del lenguaje (no del compilador); se fija en `Cargo.toml` | `edition = "2024"` | `-std=c++20` |
| `Cargo.lock` | Fija versiones exactas de cada dependencia | 179 paquetes bloqueados | `package-lock.json` |
| `mod model;` | Declara un módulo: le dice al compilador que incluya `src/model.rs`. Sin esa línea el archivo se ignora | `mod model;` en `main.rs` | `#include` / `import`, pero explícito |
| `struct` + `#[derive(...)]` | Tipo con campos. `derive` genera implementaciones de traits automáticamente | `#[derive(Debug, Clone, Deserialize)]` | `struct` de C++ / `interface` de TS, más generación de código |
| `Deserialize` | Trait de serde: "este tipo se puede construir desde JSON" | `serde_json::from_str::<Glossary>(text)` | `JSON.parse(text) as Glossary`, pero validado de verdad |
| `String` vs `&str` | `String` es dueño de su texto (heap); `&str` solo lo mira. Los structs de datos usan `String` para ser dueños | `pub term: String` | `std::string` vs `std::string_view` |
| `Result<T, E>` | Éxito (`Ok(T)`) o error (`Err(E)`); obliga a manejar el error | `fn from_json(..) -> Result<Self, serde_json::Error>` | Excepciones de C++/TS, pero visibles en el tipo |
| `match` | Revisa todos los casos de un enum; si olvidas uno, no compila | `match Glossary::bundled() { Ok(g) => .., Err(e) => .. }` | `switch` exhaustivo |
| `include_str!` | Macro que mete un archivo de texto dentro del binario en compilación | `include_str!("../data/glossary.json")` | `#embed` de C23 / `import x from './x.json'` |
| `#[cfg(test)]` | Código que solo existe al correr `cargo test` | `mod tests { #[test] fn .. }` | Archivo de tests aparte (gtest / vitest) |
| `#[allow(dead_code)]` | Silencia el aviso de "código sin usar". Aquí es temporal hasta B4 | en `mod model;` | `[[maybe_unused]]` |
| `unwrap` / `expect` | Sacan el valor o hacen `panic!`. Prohibidos en la app; solo en tests | `.expect("must parse")` en tests | `!` de TS / `.value()` de `std::optional` |
| `enum` (`Lang`) | Tipo con un conjunto cerrado de variantes; el `match` obliga a cubrirlas todas | `enum Lang { Es, En }` | `enum class` de C++ / unión de strings de TS (`'es' \| 'en'`) |
| `Option<T>` | "Hay un valor (`Some`) o no (`None`)". Reemplaza a `null`/`undefined` | `cat: Option<String>`; `None` = "todas" | `std::optional<T>` / `T \| undefined` |
| Lifetime `'a` | Dice cuánto vive una referencia y de quién depende. `filter_entries<'a>` devuelve refs que viven tanto como `entries` | `fn filter_entries<'a>(entries: &'a [GlossEntry], ..) -> Vec<&'a GlossEntry>` | Evita el *dangling pointer* de C++; en TS no existe |
| `&[T]` (slice) | Vista prestada de una secuencia contigua; acepta `Vec<T>` y arrays | parámetro `entries: &[GlossEntry]` | `std::span<T>` |
| Iteradores (`iter().filter().collect()`) | Cadena perezosa de transformaciones; no se ejecuta hasta `collect()` | en `filter_entries` | `.filter().map()` de arrays en JS, pero sin crear arrays intermedios |
| `ReadSignal<T>` / `set_x.set(..)` | Mitad lectora y mitad escritora de una señal. Se pasa solo la mitad que necesita el hijo | `lang: ReadSignal<Lang>` como prop | Pasar `value` sin `setValue` como prop |
| `StoredValue` | Handle `Copy` a datos que no cambian, para usarlos en varios closures sin `clone()` | `StoredValue::new(glossary)` | Un `useRef`/constante compartida |
| `move \|\| ...` en `view!` | Un closure en el HTML es un valor reactivo: se re-ejecuta cuando cambia una señal que lee | `{move \|\| ui(lang.get()).title}` | Un `computed` de Vue / selector de Solid |
| `class:on=...`, `prop:value`, `on:input` | Directivas de Leptos: clase condicional, propiedad del DOM, evento | `class:on=move \|\| cat.get().is_none()` | `classList.toggle`, `el.value`, `addEventListener` |
| `.into_any()` | Unifica dos vistas de tipos distintos (rama `if`/`match`) en un solo tipo | `view!{..}.into_any()` en ambas ramas | `ReactNode` genérico |
| `<link data-trunk rel="css">` | Trunk procesa el CSS, le pone hash al nombre y lo enlaza en `dist/` | en `index.html` | Importar CSS en Vite |
