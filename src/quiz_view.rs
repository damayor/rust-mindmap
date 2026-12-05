//! Quiz tab: setup screen, question screen and result screen.
//! The rules live in `quiz.rs`; this file only draws and forwards clicks.

use leptos::ev;
use leptos::prelude::*;

use crate::model::{Glossary, UiTexts};
use crate::quiz::{self, Pool, Rng, Session, Settings};
use crate::storage::Progress;

/// A new generator seeded from the browser clock (`performance.now()`).
fn new_rng() -> Rng {
    let ms = window().performance().map_or(0.0, |p| p.now());
    Rng::new(ms.to_bits())
}

#[component]
pub fn QuizView(
    data: StoredValue<Glossary>,
    texts: StoredValue<UiTexts>,
    progress: RwSignal<Progress>,
    /// True while this tab is the visible one (keyboard shortcuts only then).
    active: Signal<bool>,
) -> impl IntoView {
    let lang = Signal::derive(move || progress.with(|p| p.lang));
    let settings = RwSignal::new(Settings::default());
    let session = RwSignal::new(None::<Session>);

    // UI text by key. A missing key shows the key itself instead of crashing.
    let t = move |key: &'static str| -> String {
        texts.with_value(|u| u.get(lang.get(), key).unwrap_or(key).to_string())
    };

    let available = move || {
        let s = settings.get();
        data.with_value(|g| {
            progress.with(|p| quiz::pool_indices(&g.entries, p, s.pool, s.cat.as_deref()).len())
        })
    };

    let start = move || {
        let questions = data.with_value(|g| {
            progress.with(|p| quiz::build_questions(&g.entries, p, &settings.get(), &mut new_rng()))
        });
        if !questions.is_empty() {
            session.set(Some(Session::new(questions)));
        }
    };
    let answer = move |entry: usize| {
        session.update(|s| {
            if let Some(s) = s {
                s.answer(entry);
            }
        })
    };
    let next = move || {
        session.update(|s| {
            if let Some(s) = s {
                s.next();
            }
        })
    };

    // 1-4 answer, Enter/Space continue. `window_event_listener` is removed
    // automatically when the component is dropped.
    window_event_listener(ev::keydown, move |e| {
        if !active.get() {
            return;
        }
        let Some(s) = session.get() else { return };
        let key = e.key();
        if s.chosen.is_none() {
            let option = key
                .parse::<usize>()
                .ok()
                .and_then(|n| n.checked_sub(1))
                .and_then(|k| s.current().and_then(|q| q.options.get(k).copied()));
            if let Some(entry) = option {
                e.prevent_default();
                answer(entry);
            }
        } else if (key == "Enter" || key == " ") && !s.is_finished() {
            e.prevent_default();
            next();
        }
    });

    let setup_view = move || {
        let s = settings.get();
        let n = available();
        let pools = [
            (Pool::Pending, t("qPoolPending")),
            (Pool::Prio, format!("★ {}", t("qPoolPrio"))),
            (Pool::All, t("qPoolAll")),
        ];
        let cats = data.with_value(|g| {
            g.categories
                .iter()
                .map(|c| {
                    (
                        c.id.clone(),
                        c.name.get(lang.get()).to_string(),
                        c.color.clone(),
                    )
                })
                .collect::<Vec<_>>()
        });
        view! {
            <div class="qcard">
                <h2 style="margin:0 0 4px;font-size:20px">{t("qTitle")}</h2>
                <p class="hint" style="margin:0 0 16px">{t("qSub")}</p>
                <div class="row">
                    <span class="lbl">{t("qPool")}</span>
                    {pools
                        .into_iter()
                        .map(|(pool, name)| {
                            view! {
                                <button
                                    class:on=s.pool == pool
                                    on:click=move |_| settings.update(|x| x.pool = pool)
                                >
                                    {name}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="row">
                    <span class="lbl">{t("qCat")}</span>
                    <button
                        class:on=s.cat.is_none()
                        on:click=move |_| settings.update(|x| x.cat = None)
                    >
                        {t("allF")}
                    </button>
                    {cats
                        .into_iter()
                        .map(|(id, name, color)| {
                            let on = s.cat.as_deref() == Some(id.as_str());
                            view! {
                                <button
                                    class="cat-btn"
                                    class:on=on
                                    style=format!("--k:{color}")
                                    on:click=move |_| settings.update(|x| x.cat = Some(id.clone()))
                                >
                                    {name}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <div class="row">
                    <span class="lbl">{t("qLen")}</span>
                    {[5usize, 10, 20]
                        .into_iter()
                        .map(|len| {
                            view! {
                                <button
                                    class:on=s.len == len
                                    on:click=move |_| settings.update(|x| x.len = len)
                                >
                                    {len}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                <p class="hint" style="margin:10px 0 14px">
                    {format!("{n} {}. {}", t("qAvail"), t("qWeight"))}
                </p>
                {(n == 0).then(|| view! { <p class="hint">{t("qNoPool")}</p> })}
                <button class="btn primary" disabled=n == 0 on:click=move |_| start()>
                    {t("qStart")}
                </button>
            </div>
        }
        .into_any()
    };

    let result_view = move |s: Session| {
        let total = s.questions.len();
        let pct = s.percent();
        let msg = if s.missed.is_empty() {
            t("qPerfect")
        } else if pct >= 80 {
            t("qMsgHi")
        } else if pct >= 50 {
            t("qMsgMid")
        } else {
            t("qMsgLo")
        };
        let missed = data.with_value(|g| {
            s.missed
                .iter()
                .map(|&i| {
                    let e = &g.entries[i];
                    let color = g
                        .categories
                        .iter()
                        .find(|c| c.id == e.cat)
                        .map_or("#8b9bab", |c| c.color.as_str());
                    view! {
                        <li style=format!("--k:{color}")>
                            <b>{e.term.clone()}</b>
                            ": "
                            {e.definition(lang.get()).to_string()}
                        </li>
                    }
                })
                .collect_view()
        });
        let terms: Vec<String> = data.with_value(|g| {
            s.missed
                .iter()
                .map(|&i| g.entries[i].term.clone())
                .collect()
        });
        let all_prio = progress.with(|p| terms.iter().all(|x| p.prio.contains(x)));
        let has_missed = !terms.is_empty();
        view! {
            <div class="qcard">
                <div class="qhead">
                    <b>{t("qDone")}</b>
                    <span>{t("qStreak")}": " <b>{s.best}</b></span>
                </div>
                <div class="qscore">
                    {format!("{} / {total} ", s.score)}
                    <span style="font-size:20px;color:var(--mut)">{format!("({pct}%)")}</span>
                </div>
                <p>{msg}</p>
                {has_missed
                    .then(|| {
                        view! {
                            <h4 style="margin:16px 0 0;font-size:12px;text-transform:uppercase;letter-spacing:.06em;color:var(--mut)">
                                {t("qMissed")}
                            </h4>
                            <ul class="qmiss">{missed}</ul>
                        }
                    })}
                <div class="qbtns">
                    <button class="btn primary" on:click=move |_| start()>{t("qAgain")}</button>
                    {has_missed
                        .then(|| {
                            view! {
                                <button
                                    class="btn"
                                    disabled=all_prio
                                    on:click=move |_| {
                                        progress
                                            .update(|p| terms.iter().for_each(|x| p.add_prio(x)))
                                    }
                                >
                                    {if all_prio { "★ ✓".to_string() } else { format!("★ {}", t("qPrioMissed")) }}
                                </button>
                            }
                        })}
                    <button class="btn" on:click=move |_| session.set(None)>
                        {t("qSettings")}
                    </button>
                </div>
            </div>
        }
        .into_any()
    };

    let question_view = move |s: Session| {
        let Some(q) = s.current().cloned() else {
            return result_view(s);
        };
        let total = s.questions.len();
        let answered = s.chosen.is_some();
        let (term, cat_name, cat_color, masked) = data.with_value(|g| {
            let e = &g.entries[q.answer];
            let cat = g.categories.iter().find(|c| c.id == e.cat);
            (
                e.term.clone(),
                cat.map(|c| c.name.get(lang.get()).to_string())
                    .unwrap_or_default(),
                cat.map_or("#8b9bab".to_string(), |c| c.color.clone()),
                quiz::mask_definition(&e.term, e.definition(lang.get())),
            )
        });
        let options = data.with_value(|g| {
            q.options
                .iter()
                .enumerate()
                .map(|(k, &idx)| {
                    let e = &g.entries[idx];
                    let color = g
                        .categories
                        .iter()
                        .find(|c| c.id == e.cat)
                        .map_or("#8b9bab", |c| c.color.as_str());
                    let state = match s.chosen {
                        Some(_) if idx == q.answer => "right",
                        Some(c) if idx == c => "wrong",
                        Some(_) => "faded",
                        None => "",
                    };
                    view! {
                        <button
                            class=format!("qopt {state}")
                            style=format!("--k:{color}")
                            disabled=answered
                            on:click=move |_| answer(idx)
                        >
                            <span class="n">{k + 1}</span>
                            {e.term.clone()}
                        </button>
                    }
                })
                .collect_view()
        });
        let correct = s.chosen == Some(q.answer);
        let is_prio = progress.with(|p| p.prio.contains(&term));
        let is_done = progress.with(|p| p.done.contains(&term));
        let (term_p, term_d) = (term.clone(), term.clone());
        let progress_pct = (s.index + usize::from(answered)) as f64 / total as f64 * 100.0;
        let last = s.index + 1 >= total;
        let feedback = answered.then(|| {
            view! {
                <div class="qfb" class:ok=correct class:bad=!correct>
                    {if correct {
                        format!("✓ {}", t("qRight"))
                    } else {
                        format!("✗ {}: ", t("qWrongIs"))
                    }}
                    {(!correct).then(|| view! { <b>{term.clone()}</b> })}
                </div>
                <div class="qbtns">
                    <button class="btn primary" on:click=move |_| next()>
                        {if last { t("qFinish") } else { t("qNext") }}
                    </button>
                    <button
                        class="btn"
                        class:on=is_prio
                        on:click=move |_| progress.update(|p| p.toggle_prio(&term_p))
                    >
                        {format!("★ {}", t(if is_prio { "btnPrioOn" } else { "btnPrio" }))}
                    </button>
                    <button
                        class="btn"
                        class:on=is_done
                        on:click=move |_| progress.update(|p| p.toggle_done(&term_d))
                    >
                        {format!("✓ {}", t(if is_done { "btnDoneOn" } else { "btnDone" }))}
                    </button>
                </div>
            }
        });
        view! {
            <div class="qcard">
                <div class="qhead">
                    <span>{t("qQ")}" " <b>{format!("{}/{total}", s.index + 1)}</b></span>
                    <span>{t("qHits")}": " <b>{s.score}</b></span>
                    <span>
                        {t("qStreak")}": " <b>{s.streak}</b>
                        {if s.streak >= 3 { " 🔥" } else { "" }}
                    </span>
                    <span style="margin-left:auto">
                        <button
                            class="btn"
                            style="padding:3px 10px;font-size:12px"
                            on:click=move |_| session.set(None)
                        >
                            {t("qSettings")}
                        </button>
                    </span>
                </div>
                <div class="qprog">
                    <i style=format!("width:{progress_pct}%")></i>
                </div>
                <span class="qcat" style=format!("--k:{cat_color}")>{cat_name}</span>
                <p class="qdef">{masked}</p>
                <div class="qopts">{options}</div>
                {feedback}
                <p class="qkeys">{t("qKeys")}</p>
            </div>
        }
        .into_any()
    };

    view! {
        <div class="qwrap">
            {move || match session.get() {
                None => setup_view(),
                Some(s) => question_view(s),
            }}
        </div>
    }
}
