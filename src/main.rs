mod glossary;
mod i18n;
// TODO(B4): remove once every field of the model is read by some component.
#[allow(dead_code)]
mod model;

use leptos::prelude::*;

use glossary::GlossaryView;
use i18n::ui;
use model::{Glossary, Lang};

#[component]
fn App() -> impl IntoView {
    let (lang, set_lang) = signal(Lang::Es);

    // `match` on a Result forces us to handle the error case; no unwrap().
    let body = match Glossary::bundled() {
        Ok(g) => view! { <GlossaryView glossary=g lang=lang /> }.into_any(),
        Err(e) => view! { <p class="empty">{format!("Error: {e}")}</p> }.into_any(),
    };

    view! {
        <header>
            <h1>{move || ui(lang.get()).title}</h1>
        </header>
        <nav>
            <button class="on">{move || ui(lang.get()).tab_glossary}</button>
            <div class="lang" role="group" aria-label="Language / Idioma">
                <button class:on=move || lang.get() == Lang::Es on:click=move |_| set_lang.set(Lang::Es)>
                    "ES"
                </button>
                <button class:on=move || lang.get() == Lang::En on:click=move |_| set_lang.set(Lang::En)>
                    "EN"
                </button>
            </div>
        </nav>
        <main>{body}</main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
