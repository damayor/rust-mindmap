mod glossary;
mod highlight;
mod i18n;
// TODO(B4): remove once every field of the model is read by some component.
#[allow(dead_code)]
mod model;
mod quiz;
mod quiz_view;
mod storage;
mod syntax_view;
mod tabs;

use leptos::prelude::*;

use glossary::GlossaryView;
use i18n::ui;
use model::{Glossary, Lang, Syntax, UiTexts};
use quiz_view::QuizView;
use storage::Progress;
use syntax_view::SyntaxView;
use tabs::Tab;

#[component]
fn App() -> impl IntoView {
    // One signal holds everything that is saved. It is read once from
    // `localStorage` here and written back whenever it changes.
    let progress = RwSignal::new(storage::load());
    Effect::new(move |_| storage::save(&progress.get()));
    let lang = Signal::derive(move || progress.with(|p: &Progress| p.lang));
    let set_lang = move |l: Lang| progress.update(|p| p.lang = l);

    let (tab, set_tab) = signal(Tab::Glossary);

    let active_quiz = Signal::derive(move || tab.get() == Tab::Quiz);

    // `match` on a pair of Results: both must parse, otherwise show the error.
    // No unwrap(). `StoredValue` makes the data a Copy handle shared by the views.
    let (glossary_view, quiz_view, syntax_view) =
        match (Glossary::bundled(), UiTexts::bundled(), Syntax::bundled()) {
            (Ok(g), Ok(u), Ok(y)) => {
                let (data, texts, syntax) = (
                    StoredValue::new(g),
                    StoredValue::new(u),
                    StoredValue::new(y),
                );
                (
                view! { <GlossaryView data=data progress=progress /> }.into_any(),
                view! { <QuizView data=data texts=texts progress=progress active=active_quiz /> }
                    .into_any(),
                view! { <SyntaxView syntax=syntax texts=texts progress=progress /> }.into_any(),
            )
            }
            (Err(e), _, _) | (_, Err(e), _) => (
                view! { <p class="empty">{format!("Error: {e}")}</p> }.into_any(),
                ().into_any(),
                ().into_any(),
            ),
            (_, _, Err(e)) => (
                view! { <p class="empty">{format!("Error: {e}")}</p> }.into_any(),
                ().into_any(),
                ().into_any(),
            ),
        };

    view! {
        <header>
            <h1>{move || ui(lang.get()).title}</h1>
        </header>
        <nav>
            {Tab::ALL
                .into_iter()
                .map(|t| {
                    view! {
                        <button class:on=move || tab.get() == t on:click=move |_| set_tab.set(t)>
                            {move || ui(lang.get()).tab(t)}
                        </button>
                    }
                })
                .collect_view()}
            <div class="lang" role="group" aria-label="Language / Idioma">
                <button class:on=move || lang.get() == Lang::Es on:click=move |_| set_lang(Lang::Es)>
                    "ES"
                </button>
                <button class:on=move || lang.get() == Lang::En on:click=move |_| set_lang(Lang::En)>
                    "EN"
                </button>
            </div>
        </nav>
        <main>
            // Every view stays mounted and is only hidden, so the glossary keeps
            // its search text and filters when you switch tabs.
            <div hidden=move || tab.get() != Tab::Glossary>{glossary_view}</div>
            <div hidden=move || tab.get() != Tab::Quiz>{quiz_view}</div>
            <div hidden=move || tab.get() != Tab::Syntax>{syntax_view}</div>
            {Tab::ALL
                .into_iter()
                .filter(|t| !t.is_implemented())
                .map(|t| {
                    view! {
                        <div class="empty" hidden=move || tab.get() != t>
                            {move || format!("{}: {}", ui(lang.get()).tab(t), ui(lang.get()).soon)}
                        </div>
                    }
                })
                .collect_view()}
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
