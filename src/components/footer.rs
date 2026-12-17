use leptos::prelude::*;

use crate::content::ABOUT;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container">
                <span>"© " {ABOUT.name}</span>
                <span class="muted">"Built with Rust, Leptos and WebAssembly"</span>
            </div>
        </footer>
    }
}
