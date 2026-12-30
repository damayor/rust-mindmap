//! Manual sync: copy the progress as a text code and import it on another device.

use leptos::prelude::*;

use crate::i18n::ui;
use crate::storage::Progress;

/// Result of the last import, shown under the button.
#[derive(Clone, Copy)]
enum Outcome {
    Added(usize),
    Invalid,
}

#[component]
pub fn SyncView(progress: RwSignal<Progress>) -> impl IntoView {
    let lang = Signal::derive(move || progress.with(|p| p.lang));
    let (pasted, set_pasted) = signal(String::new());
    let (outcome, set_outcome) = signal(None::<Outcome>);
    // Empty if serializing fails: there is nothing useful to copy then.
    let code = move || progress.with(|p| p.to_json().unwrap_or_default());

    let import = move |_| match Progress::from_import(&pasted.get()) {
        Ok(other) => {
            let mut added = 0;
            progress.update(|p| added = p.merge(other));
            set_outcome.set(Some(Outcome::Added(added)));
            set_pasted.set(String::new());
        }
        Err(_) => set_outcome.set(Some(Outcome::Invalid)),
    };

    view! {
        <details class="sync">
            <summary>{move || ui(lang.get()).sync_title}</summary>
            <p>{move || ui(lang.get()).sync_help}</p>
            // The code stays visible so it can be selected by hand if the
            // browser refuses the clipboard.
            <textarea readonly rows="3" prop:value=code></textarea>
            <button on:click=move |_| {
                let _ = window().navigator().clipboard().write_text(&code());
            }>{move || ui(lang.get()).sync_copy}</button>
            <textarea
                rows="3"
                placeholder=move || ui(lang.get()).sync_paste
                prop:value=pasted
                on:input=move |ev| set_pasted.set(event_target_value(&ev))
            ></textarea>
            <button on:click=import>{move || ui(lang.get()).sync_import}</button>
            <p role="status">
                {move || {
                    outcome
                        .get()
                        .map(|o| match o {
                            Outcome::Added(n) => format!("{} {n}", ui(lang.get()).sync_added),
                            Outcome::Invalid => ui(lang.get()).sync_bad.to_string(),
                        })
                }}
            </p>
        </details>
    }
}
