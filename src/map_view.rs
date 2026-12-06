//! Mind-map tab: the SVG drawn from `layout.rs` and the detail panel.

use leptos::prelude::*;

use crate::layout::{self, CENTER, HEIGHT, WIDTH};
use crate::model::{Glossary, Skills, UiTexts};
use crate::storage::Progress;
use crate::tabs::Tab;

const FALLBACK_COLOR: &str = "#8b9bab";

#[component]
pub fn MapView(
    skills: StoredValue<Skills>,
    glossary: StoredValue<Glossary>,
    texts: StoredValue<UiTexts>,
    progress: RwSignal<Progress>,
    goto: RwSignal<Option<String>>,
    set_tab: WriteSignal<Tab>,
) -> impl IntoView {
    let lang = Signal::derive(move || progress.with(|p| p.lang));
    let selected = RwSignal::new(None::<u32>);
    // Branch whose skills are highlighted (the others fade).
    let highlight = RwSignal::new(None::<String>);

    let t = move |key: &'static str| -> String {
        texts.with_value(|u| u.get(lang.get(), key).unwrap_or(key).to_string())
    };
    let cat_color = move |id: &str| -> String {
        skills.with_value(|s| {
            s.categories
                .iter()
                .find(|c| c.id == id)
                .map_or(FALLBACK_COLOR.to_string(), |c| c.color.clone())
        })
    };

    // The geometry only depends on the language (label wrapping).
    let map = Memo::new(move |_| {
        skills.with_value(|s| layout::layout(&s.categories, &s.skills, lang.get()))
    });

    let is_dim = move |cat: String| move || highlight.get().is_some_and(|h| h != cat);

    let svg_body = move || {
        let m = map.get();
        let links = m
            .branches
            .iter()
            .map(|b| (b.id.clone(), CENTER, b.at))
            .chain(m.leaves.iter().map(|l| (l.cat.clone(), l.from, l.at)))
            .map(|(cat, from, to)| {
                view! {
                    <line
                        class="link"
                        class:dim=is_dim(cat)
                        x1=from.x
                        y1=from.y
                        x2=to.x
                        y2=to.y
                    />
                }
            })
            .collect_view();

        let leaves = m
            .leaves
            .iter()
            .map(|l| {
                let (n, cat) = (l.n, l.cat.clone());
                let seen = move || progress.with(|p| p.skills_seen.contains(&n));
                let anchor = if l.anchor_end { "end" } else { "start" };
                let x = l.text_at.x;
                let tspans = l
                    .lines
                    .iter()
                    .enumerate()
                    .map(|(k, line)| {
                        let line = line.clone();
                        let dy = if k == 0 { None } else { Some("15") };
                        let first = k == 0;
                        view! {
                            <tspan x=x dy=dy>
                                {move || {
                                    if first && seen() { format!("✓ {line}") } else { line.clone() }
                                }}
                            </tspan>
                        }
                    })
                    .collect_view();
                view! {
                    <g
                        class="leaf"
                        class:sel=move || selected.get() == Some(n)
                        class:dim=is_dim(cat.clone())
                        class:seen=seen
                        tabindex="0"
                        role="button"
                        on:click=move |_| selected.set(Some(n))
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" || ev.key() == " " {
                                ev.prevent_default();
                                selected.set(Some(n));
                            }
                        }
                    >
                        <circle cx=l.at.x cy=l.at.y r="8" fill=cat_color(&cat) stroke="#0f1419" />
                        <text x=x y=l.text_at.y text-anchor=anchor>
                            {tspans}
                        </text>
                    </g>
                }
            })
            .collect_view();

        let branches = m
            .branches
            .iter()
            .map(|b| {
                let id = b.id.clone();
                let id_click = b.id.clone();
                let label: Vec<String> = skills.with_value(|s| {
                    s.categories
                        .iter()
                        .find(|c| c.id == id)
                        .map(|c| c.lines.get(lang.get()).to_vec())
                        .unwrap_or_default()
                });
                let tspans = label
                    .into_iter()
                    .enumerate()
                    .map(|(k, line)| {
                        let dy = if k == 0 { "0" } else { "15" };
                        view! {
                            <tspan x=b.at.x dy=dy>
                                {line}
                            </tspan>
                        }
                    })
                    .collect_view();
                view! {
                    <g
                        class="cat"
                        class:dim=is_dim(id.clone())
                        on:click=move |_| {
                            highlight
                                .update(|h| {
                                    *h = if h.as_deref() == Some(id_click.as_str()) {
                                        None
                                    } else {
                                        Some(id_click.clone())
                                    };
                                })
                        }
                    >
                        <circle cx=b.at.x cy=b.at.y r="56" fill=cat_color(&id) />
                        <text x=b.at.x y=b.at.y - 2.0>
                            {tspans}
                        </text>
                    </g>
                }
            })
            .collect_view();

        let total = skills.with_value(|s| s.skills.len());
        view! {
            <g>{links}</g>
            <g>{leaves} {branches}</g>
            <g class="center">
                <circle cx=CENTER.x cy=CENTER.y r="72" />
                <text x=CENTER.x y=CENTER.y + 4.0>"Rust"</text>
                <text x=CENTER.x y=CENTER.y + 26.0 class="sub">
                    {move || t("centerSub").replace("{s}", &total.to_string())}
                </text>
            </g>
        }
    };

    let legend = move || {
        let (items, total) = skills.with_value(|s| {
            let items: Vec<(String, String)> = s
                .categories
                .iter()
                .map(|c| (c.color.clone(), c.name.get(lang.get()).to_string()))
                .collect();
            (items, s.skills.len())
        });
        let seen = progress.with(|p| p.skills_seen.len());
        view! {
            {items
                .into_iter()
                .map(|(color, name)| view! { <span style=format!("--k:{color}")>{name}</span> })
                .collect_view()}
            <span style="--k:#52c48a">
                {format!("✓ {seen}/{total} {}", crate::i18n::ui(lang.get()).seen_count)}
            </span>
        }
    };

    let side = move || {
        let Some(n) = selected.get() else {
            return view! {
                <h2>{t("detail")}</h2>
                <p class="hint">{t("hint")}</p>
            }
            .into_any();
        };
        let l = lang.get();
        skills.with_value(|s| {
            let Some(skill) = s.skills.iter().find(|k| k.n == n) else {
                return ().into_any();
            };
            let cat = s.categories.iter().find(|c| c.id == skill.cat);
            let color = cat.map_or(FALLBACK_COLOR, |c| c.color.as_str());
            let cat_name = cat.map(|c| c.name.get(l).to_string()).unwrap_or_default();
            // Chips only for terms that exist in the glossary.
            let chips = glossary.with_value(|g| {
                skill
                    .terms
                    .iter()
                    .filter_map(|term| {
                        let entry = g.entries.iter().find(|e| &e.term == term)?;
                        let color = g
                            .categories
                            .iter()
                            .find(|c| c.id == entry.cat)
                            .map_or(FALLBACK_COLOR, |c| c.color.as_str());
                        Some((term.clone(), color.to_string()))
                    })
                    .map(|(term, color)| {
                        let (t_done, t_mark, t_go) = (term.clone(), term.clone(), term.clone());
                        view! {
                            <button
                                class="chip"
                                class:done=move || progress.with(|p| p.done.contains(&t_done))
                                style=format!("--k:{color}")
                                on:click=move |_| {
                                    goto.set(Some(t_go.clone()));
                                    set_tab.set(Tab::Glossary);
                                }
                            >
                                {move || {
                                    progress
                                        .with(|p| {
                                            let mark = if p.prio.contains(&t_mark) {
                                                "★ "
                                            } else if p.done.contains(&t_mark) {
                                                "✓ "
                                            } else {
                                                ""
                                            };
                                            format!("{mark}{t_mark}")
                                        })
                                }}
                            </button>
                        }
                    })
                    .collect_view()
            });
            let seen = move || progress.with(|p| p.skills_seen.contains(&n));
            view! {
                <span class="badge" style=format!("background:{color}")>
                    {cat_name}
                </span>
                <h2>{format!("{}. {}", skill.n, skill.name.get(l))}</h2>
                <p>{skill.summary.get(l).to_string()}</p>
                <h4>{t("study")}</h4>
                <ul>
                    {skill
                        .study
                        .get(l)
                        .iter()
                        .map(|x| view! { <li>{x.clone()}</li> })
                        .collect_view()}
                </ul>
                <h4>{t("terms")}</h4>
                <div class="chips">{chips}</div>
                {skill
                    .david
                    .as_ref()
                    .map(|d| {
                        view! {
                            <div class="david">
                                <b>{t("forYou")}</b>
                                " "
                                {d.get(l).to_string()}
                            </div>
                        }
                    })}
                <button
                    class="btn seenbtn"
                    class:on=seen
                    on:click=move |_| progress.update(|p| p.toggle_seen(n))
                >
                    {move || {
                        let u = crate::i18n::ui(lang.get());
                        format!("✓ {}", if seen() { u.seen_on } else { u.seen_mark })
                    }}
                </button>
            }
            .into_any()
        })
    };

    view! {
        <section class="map-wrap">
            <div class="map">
                <svg
                    viewBox=format!("0 0 {WIDTH} {HEIGHT}")
                    role="img"
                    aria-label="Rust skills mind map"
                >
                    {svg_body}
                </svg>
                <div class="legend">{legend}</div>
            </div>
            <aside class="side">{side}</aside>
        </section>
    }
}
