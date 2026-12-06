//! Glossary tab: search box, category filter and the list of term cards.

use leptos::prelude::*;

use crate::i18n::ui;
use crate::model::{Glossary, filter_entries};
use crate::storage::{Progress, Status};

#[component]
pub fn GlossaryView(
    data: StoredValue<Glossary>,
    progress: RwSignal<Progress>,
    /// A term sent from another tab (the map): search for it with no filters.
    goto: RwSignal<Option<String>>,
) -> impl IntoView {
    let lang = Signal::derive(move || progress.with(|p| p.lang));
    // `data` never changes, so it is not a signal. `StoredValue` is a Copy
    // handle that lets every closure below read it without `clone()`.
    let (query, set_query) = signal(String::new());
    let (cat, set_cat) = signal::<Option<String>>(None);
    let (status, set_status) = signal(Status::Pending);

    // Another tab asked to show a term: reset the filters, search for it and
    // clear the request so the same term can be asked again later.
    Effect::new(move |_| {
        if let Some(term) = goto.get() {
            set_query.set(term);
            set_cat.set(None);
            set_status.set(Status::All);
            goto.set(None);
        }
    });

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
            let mut found = filter_entries(&g.entries, cat.get().as_deref(), &query.get(), lang.get());
            let st = status.get();
            progress.with(|p| {
                found.retain(|e| p.matches(&e.term, st));
                // Stable sort: priority terms first, alphabetical order kept inside each group.
                found.sort_by_key(|e| !p.prio.contains(&e.term));
            });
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
                    // `StoredValue` is `Copy`, so the closures below that capture it are
                    // `Copy` too and can be used several times without `clone()`.
                    let term = StoredValue::new(e.term.clone());
                    let is_prio = move || progress.with(|p| term.with_value(|t| p.prio.contains(t)));
                    let is_done = move || progress.with(|p| term.with_value(|t| p.done.contains(t)));
                    view! {
                        <div
                            class="term"
                            class:isprio=is_prio
                            class:isdone=is_done
                            style=format!("--k:{color}")
                        >
                            <div class="top">
                                <div>
                                    <small>{cat_name}</small>
                                    <b>{e.term.clone()}</b>
                                </div>
                                <div class="acts">
                                    <button
                                        class="star"
                                        class:on=is_prio
                                        title=move || if is_prio() { ui(lang.get()).t_prio_on } else { ui(lang.get()).t_prio }
                                        on:click=move |_| progress.update(|p| term.with_value(|t| p.toggle_prio(t)))
                                    >
                                        {move || format!("★ {}", if is_prio() { ui(lang.get()).btn_prio_on } else { ui(lang.get()).btn_prio })}
                                    </button>
                                    <button
                                        class="ok"
                                        class:on=is_done
                                        title=move || if is_done() { ui(lang.get()).t_done_on } else { ui(lang.get()).t_done }
                                        on:click=move |_| progress.update(|p| term.with_value(|t| p.toggle_done(t)))
                                    >
                                        {move || format!("✓ {}", if is_done() { ui(lang.get()).btn_done_on } else { ui(lang.get()).btn_done })}
                                    </button>
                                </div>
                            </div>
                            <p>{e.definition(lang.get()).to_string()}</p>
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        })
    };

    let status_buttons = move || {
        let u = ui(lang.get());
        [
            (Status::Pending, u.st_pending),
            (Status::Prio, u.st_prio),
            (Status::Done, u.st_done),
            (Status::All, u.st_all),
        ]
        .into_iter()
        .map(|(st, label)| {
            view! {
                <button class:on=move || status.get() == st on:click=move |_| set_status.set(st)>
                    {label}
                </button>
            }
        })
        .collect_view()
    };

    let count = move || {
        let u = ui(lang.get());
        data.with_value(|g| {
            let st = status.get();
            let n = progress.with(|p| {
                filter_entries(&g.entries, cat.get().as_deref(), &query.get(), lang.get())
                    .iter()
                    .filter(|e| p.matches(&e.term, st))
                    .count()
            });
            let (np, nd) = progress.with(|p| (p.prio.len(), p.done.len()));
            format!(
                "{n} {} {} {} · {np} {} · {nd} {}",
                u.of,
                g.entries.len(),
                u.terms,
                u.prio,
                u.done
            )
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
            <div class="row">
                <span class="lbl">{move || ui(lang.get()).status}</span>
                {status_buttons}
            </div>
            <div class="stats">
                <span>{count}</span>
            </div>
            <div class="gl">{cards}</div>
        </section>
    }
}
