mod glossary;
mod highlight;
mod i18n;
mod layout;
mod map_view;
// TODO: remove when the C++ to Rust and Roadmap tabs read `Bridge` and `Route`.
#[allow(dead_code)]
mod model;
mod quiz;
mod quiz_view;
mod storage;
mod sync_view;
mod syntax_view;
mod tabs;
mod units;

use leptos::prelude::*;

use glossary::GlossaryView;
use i18n::ui;
use map_view::MapView;
use model::{Glossary, Lang, Skills, Syntax, UiTexts};
use quiz_view::QuizView;
use storage::Progress;
use sync_view::SyncView;
use syntax_view::SyntaxView;
use tabs::Tab;

/// Everything parsed from `data/*.json`.
struct Data {
    glossary: Glossary,
    texts: UiTexts,
    syntax: Syntax,
    skills: Skills,
}

impl Data {
    fn load() -> Result<Self, serde_json::Error> {
        Ok(Self {
            glossary: Glossary::bundled()?,
            texts: UiTexts::bundled()?,
            syntax: Syntax::bundled()?,
            skills: Skills::bundled()?,
        })
    }
}

/// The rendered content of each tab.
struct Views {
    map: AnyView,
    glossary: AnyView,
    syntax: AnyView,
    quiz: AnyView,
}

#[component]
fn App() -> impl IntoView {
    // One signal holds everything that is saved. It is read once from
    // `localStorage` here and written back whenever it changes.
    let progress = RwSignal::new(storage::load());
    Effect::new(move |_| storage::save(&progress.get()));
    let lang = Signal::derive(move || progress.with(|p: &Progress| p.lang));
    let set_lang = move |l: Lang| progress.update(|p| p.lang = l);

    let (tab, set_tab) = signal(Tab::Map);
    let active_quiz = Signal::derive(move || tab.get() == Tab::Quiz);
    // A glossary term requested from the map (see `GlossaryView`).
    let goto = RwSignal::new(None::<String>);

    // All bundled data is parsed up front with `?`: the first failure becomes
    // the error shown on screen. No unwrap(). `StoredValue` makes each dataset
    // a Copy handle that the views share without cloning.
    let views = match Data::load() {
        Ok(d) => {
            let glossary = StoredValue::new(d.glossary);
            let texts = StoredValue::new(d.texts);
            let syntax = StoredValue::new(d.syntax);
            let skills = StoredValue::new(d.skills);
            Views {
                map: view! { <MapView skills glossary texts progress goto set_tab /> }.into_any(),
                glossary: view! { <GlossaryView data=glossary progress goto /> }.into_any(),
                syntax: view! { <SyntaxView syntax texts progress /> }.into_any(),
                quiz: view! { <QuizView data=glossary texts progress active=active_quiz /> }
                    .into_any(),
            }
        }
        Err(e) => Views {
            map: view! { <p class="empty">{format!("Error: {e}")}</p> }.into_any(),
            glossary: ().into_any(),
            syntax: ().into_any(),
            quiz: ().into_any(),
        },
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
            <div hidden=move || tab.get() != Tab::Map>{views.map}</div>
            <div hidden=move || tab.get() != Tab::Glossary>{views.glossary}</div>
            <div hidden=move || tab.get() != Tab::Syntax>{views.syntax}</div>
            <div hidden=move || tab.get() != Tab::Quiz>{views.quiz}</div>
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
            <SyncView progress />
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
