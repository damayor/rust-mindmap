//! Syntax tab: search, group filter, optional C++ comparison and the snippet cards.

use std::time::Duration;

use leptos::prelude::*;

use crate::highlight::tokenize;
use crate::i18n::ui;
use crate::model::{Snippet, Syntax, UiTexts, filter_snippets};
use crate::storage::Progress;
use crate::units::{split_units, unit_key};

/// Highlighted code: each token becomes a `<span class=...>`. The text is
/// escaped by Leptos, so there is no manual `&lt;` replacement as in the JS.
fn code_view(code: &str, lang: &str) -> impl IntoView + use<> {
    tokenize(code, lang)
        .into_iter()
        .map(|(kind, text)| view! { <span class=kind.class()>{text.to_string()}</span> })
        .collect_view()
}

/// Copies text to the clipboard. Fire and forget: if the browser refuses
/// (no permission, insecure page) nothing happens, like the JS version.
fn copy_to_clipboard(text: &str) {
    let _ = window().navigator().clipboard().write_text(text);
}

#[component]
pub fn SyntaxView(
    syntax: StoredValue<Syntax>,
    texts: StoredValue<UiTexts>,
    progress: RwSignal<Progress>,
) -> impl IntoView {
    let lang = Signal::derive(move || progress.with(|p| p.lang));
    let (query, set_query) = signal(String::new());
    let (group, set_group) = signal::<Option<String>>(None);
    // Id of the snippet whose "Copy" button says "Copied" for a moment.
    let (copied, set_copied) = signal::<Option<String>>(None);

    let t = move |key: &'static str| -> String {
        texts.with_value(|u| u.get(lang.get(), key).unwrap_or(key).to_string())
    };

    // Every valid unit key, computed once: the counter ignores stale saved keys.
    let valid_keys = StoredValue::new(syntax.with_value(|s| {
        s.snippets
            .iter()
            .flat_map(|y| (0..split_units(&y.code).len()).map(|i| unit_key(&y.id, i)))
            .collect::<std::collections::BTreeSet<String>>()
    }));
    let blocks_progress = move || {
        let seen = valid_keys.with_value(|v| {
            progress.with(|p| p.syntax_seen.iter().filter(|k| v.contains(*k)).count())
        });
        let total = valid_keys.with_value(|v| v.len());
        format!("✓ {seen}/{total} {}", ui(lang.get()).blocks_count)
    };

    let group_buttons = move || {
        syntax.with_value(|s| {
            s.groups
                .iter()
                .map(|g| {
                    let (id, id_on) = (g.id.clone(), g.id.clone());
                    let name = g.name.get(lang.get()).to_string();
                    view! {
                        <button
                            class="cat-btn"
                            class:on=move || group.get().as_deref() == Some(id_on.as_str())
                            style=format!("--k:{}", g.color)
                            on:click=move |_| set_group.set(Some(id.clone()))
                        >
                            {name}
                        </button>
                    }
                })
                .collect_view()
        })
    };

    let card = move |s: &Snippet, color: &str, group_name: String| {
        let l = lang.get();
        let show_cpp = progress.with(|p| p.cpp) && !s.cpp.is_empty();
        let tag = if s.check.is_some() {
            view! { <span class="tag okc">{format!("✓ {}", t("synOk"))}</span> }.into_any()
        } else if s.lang == "rust" {
            view! { <span class="tag">{t("synCrates")}</span> }.into_any()
        } else {
            view! { <span class="tag">{s.lang.clone()}</span> }.into_any()
        };
        let (id, code) = (s.id.clone(), s.code.clone());
        let id_label = id.clone();
        // One checkbox per unit; the snippet button marks or clears them all.
        let units = split_units(&s.code);
        let keys: Vec<String> = (0..units.len()).map(|i| unit_key(&s.id, i)).collect();
        let total = keys.len();
        // `StoredValue` is Copy, so closures that capture it are Copy too and
        // can be used in several places (a closure holding a `Vec` could not).
        let keys = StoredValue::new(keys);
        let seen_count = move || {
            keys.with_value(|ks| {
                progress.with(|p| ks.iter().filter(|k| p.syntax_seen.contains(*k)).count())
            })
        };
        let all_seen = move || total > 0 && seen_count() == total;
        let unit_views = units
            .iter()
            .enumerate()
            .map(|(i, u)| {
                let key = StoredValue::new(unit_key(&id_label, i));
                let on = move || progress.with(|p| key.with_value(|k| p.syntax_seen.contains(k)));
                view! {
                    <div class="unit" class:gap=u.gap class:seen=on>
                        <button
                            class="u-chk"
                            aria-pressed=move || on().to_string()
                            on:click=move |_| {
                                progress.update(|p| key.with_value(|k| p.toggle_unit(k)))
                            }
                        >
                            "✓"
                        </button>
                        <code>{code_view(u.text, &s.lang)}</code>
                    </div>
                }
            })
            .collect_view();
        view! {
            <article class="snip" style=format!("--k:{color}")>
                <small>{group_name}</small>
                <h3>{s.title.get(l).to_string()}</h3>
                <div class="bar">
                    {tag}
                    <span class="barbtns">
                        <button class:on=all_seen on:click=move |_| progress.update(|p| keys.with_value(|ks| p.toggle_units(ks)))>
                            {move || {
                                let u = ui(lang.get());
                                format!(
                                    "✓ {} {}/{total}",
                                    if all_seen() { u.seen_on } else { u.seen_mark },
                                    seen_count(),
                                )
                            }}
                        </button>
                        <button on:click=move |_| {
                            copy_to_clipboard(&code);
                            set_copied.set(Some(id.clone()));
                            set_timeout(move || set_copied.set(None), Duration::from_millis(1200));
                        }>
                            {move || {
                                if copied.get().as_deref() == Some(id_label.as_str()) {
                                    t("synCopied")
                                } else {
                                    t("synCopy")
                                }
                            }}
                        </button>
                    </span>
                </div>
                <pre class="units">{unit_views}</pre>
                {show_cpp
                    .then(|| {
                        view! {
                            <div class="cpplbl">{t("synCpp")}</div>
                            <pre class="cpp">
                                <code>{code_view(&s.cpp, "cpp")}</code>
                            </pre>
                        }
                    })}
                <p class="nt">{s.note.get(l).to_string()}</p>
            </article>
        }
    };

    let cards = move || {
        syntax.with_value(|s| {
            let found = filter_snippets(
                &s.snippets,
                group.get().as_deref(),
                &query.get(),
                lang.get(),
            );
            if found.is_empty() {
                return view! { <div class="empty">{t("synEmpty")}</div> }.into_any();
            }
            found
                .into_iter()
                .map(|y| {
                    let g = s.groups.iter().find(|g| g.id == y.group);
                    let color = g.map_or("#8b9bab", |g| g.color.as_str());
                    let name = g
                        .map(|g| g.name.get(lang.get()).to_string())
                        .unwrap_or_default();
                    card(y, color, name)
                })
                .collect_view()
                .into_any()
        })
    };

    view! {
        <section>
            <div class="tools">
                <input
                    type="search"
                    placeholder=move || t("synSearch")
                    prop:value=query
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
                <span class="hint">{blocks_progress}</span>
                <label class="chk">
                    <input
                        type="checkbox"
                        prop:checked=move || progress.with(|p| p.cpp)
                        on:change=move |ev| progress.update(|p| p.cpp = event_target_checked(&ev))
                    />
                    <span>{move || t("synShowCpp")}</span>
                </label>
            </div>
            <div class="row">
                <span class="lbl">{move || t("cat")}</span>
                <button class:on=move || group.get().is_none() on:click=move |_| set_group.set(None)>
                    {move || t("allF")}
                </button>
                {group_buttons}
            </div>
            <div class="syn">{cards}</div>
            <p class="note">{move || t("synNote")}</p>
        </section>
    }
}
