use leptos::prelude::*;
use leptos_meta::Title;

use crate::content::page_title;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text=page_title("Not found") />
        <section class="not-found">
            <h1>"404"</h1>
            <p>"There's nothing at this address."</p>
            <p><a href="/">"← Back home"</a></p>
        </section>
    }
}
