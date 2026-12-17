use leptos::prelude::*;
use leptos_router::components::A;

use crate::content::ABOUT;

#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <header class="site-header">
            <nav class="container nav">
                <a class="brand" href="/">{ABOUT.name}</a>
                <ul class="nav-links">
                    <li><A href="/projects">"Projects"</A></li>
                    <li><A href="/publications">"Publications"</A></li>
                    <li><A href="/blog">"Blog"</A></li>
                    <li><ThemeToggle /></li>
                </ul>
            </nav>
        </header>
    }
}

const THEME_KEY: &str = "theme";

/// Light/dark switch. The initial theme is set by an inline script in
/// `index.html` (before WASM loads, to avoid a flash); this reads it back.
#[component]
fn ThemeToggle() -> impl IntoView {
    let root = document().document_element();
    let initial_dark = root
        .as_ref()
        .and_then(|r| r.get_attribute("data-theme"))
        .is_some_and(|t| t == "dark");
    let dark = RwSignal::new(initial_dark);

    let toggle = move |_| {
        let next = !dark.get_untracked();
        dark.set(next);
        let theme = if next { "dark" } else { "light" };
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", theme);
        }
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item(THEME_KEY, theme);
        }
    };

    view! {
        <button
            class="theme-toggle"
            on:click=toggle
            aria-label=move || if dark.get() { "Switch to light theme" } else { "Switch to dark theme" }
            title=move || if dark.get() { "Light theme" } else { "Dark theme" }
        >
            {move || if dark.get() { "☀" } else { "☾" }}
        </button>
    }
}
