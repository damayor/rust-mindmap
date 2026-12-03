//! Glossary tab: search box, category filter and the list of term cards.

use leptos::prelude::*;

use crate::i18n::ui;
use crate::model::{Glossary, Lang, filter_entries};

#[component]
pub fn GlossaryView(glossary: Glossary, lang: ReadSignal<Lang>) -> impl IntoView {
    // The data never changes, so it is not a signal. `StoredValue` is a Copy
    // handle that lets every closure below read it without `clone()`.
    let data = StoredValue::new(glossary);
    let (query, set_query) = signal(String::new());
    let (cat, set_cat) = signal::<Option<String>>(None);

    let category_buttons = move || {
        data.with_value(|g| {
            g.categories
                .iter()
                .map(|c| {
                    let id = c.id.clone();
                    let id_on = id.clone();
                    let name = c.name.clone();
                    view! {
                        <button
                            class="cat-btn"
                            class:on=move || cat.get().as_deref() == Some(id_on.as_str())
                            style=format!("--k:{}", c.color)
                            on:click=move |_| set_cat.set(Some(id.clone()))
                        >
                            {move || name.get(lang.get()).to_string()}
                        </button>
                    }
                })
                .collect_view()
        })
    };

    let cards = move || {
        data.with_value(|g| {
            let found = filter_entries(&g.entries, cat.get().as_deref(), &query.get(), lang.get());
            if found.is_empty() {
                return view! { <div class="empty">{ui(lang.get()).empty}</div> }.into_any();
            }
            found
                .into_iter()
                .map(|e| {
                    let color = g
                        .categories
                        .iter()
                        .find(|c| c.id == e.cat)
                        .map(|c| c.color.as_str())
                        .unwrap_or("#8b9bab");
                    let cat_name = g
                        .categories
                        .iter()
                        .find(|c| c.id == e.cat)
                        .map(|c| c.name.get(lang.get()).to_string())
                        .unwrap_or_default();
                    view! {
                        <div class="term" style=format!("--k:{color}")>
                            <small>{cat_name}</small>
                            <b>{e.term.clone()}</b>
                            <p>{e.definition(lang.get()).to_string()}</p>
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        })
    };

    let count = move || {
        let u = ui(lang.get());
        data.with_value(|g| {
            let n =
                filter_entries(&g.entries, cat.get().as_deref(), &query.get(), lang.get()).len();
            format!("{n} {} {} {}", u.of, g.entries.len(), u.terms)
        })
    };

    view! {
        <section>
            <div class="tools">
                <input
                    type="search"
                    placeholder=move || ui(lang.get()).search
                    prop:value=query
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
            </div>
            <div class="row">
                <span class="lbl">{move || ui(lang.get()).category}</span>
                <button class:on=move || cat.get().is_none() on:click=move |_| set_cat.set(None)>
                    {move || ui(lang.get()).all}
                </button>
                {category_buttons}
            </div>
            <div class="stats">
                <span>{count}</span>
            </div>
            <div class="gl">{cards}</div>
        </section>
    }
}
