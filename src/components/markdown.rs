use leptos::prelude::*;

/// Renders build-time-generated HTML. Only ever pass content from `content/`
/// (author-controlled), never user input.
#[component]
pub fn Markdown(html: &'static str) -> impl IntoView {
    view! { <div class="prose" inner_html=html></div> }
}
