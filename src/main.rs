use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    // `signal` returns (reader, writer), like React's useState but fine-grained.
    let (count, set_count) = signal(0);

    view! {
        <h1>"Rust Mapa"</h1>
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "Clicks: " {count}
        </button>
    }
}

fn main() {
    leptos::mount::mount_to_body(App);
}
