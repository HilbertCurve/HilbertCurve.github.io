use std::time::Duration;

use leptos::prelude::*;
use leptos_meta::Title;
use wasm_bindgen_futures::JsFuture;

use crate::components::markdown::Markdown;
use crate::content::{ABOUT, PUBLICATIONS, Publication, page_title};

#[component]
pub fn PublicationsPage() -> impl IntoView {
    // PUBLICATIONS is sorted by year, newest first.
    let mut groups: Vec<(u16, Vec<&'static Publication>)> = Vec::new();
    for p in PUBLICATIONS {
        match groups.last_mut() {
            Some((year, list)) if *year == p.year => list.push(p),
            _ => groups.push((p.year, vec![p])),
        }
    }

    view! {
        <Title text=page_title("Publications") />
        <header class="page-header">
            <h1>"Publications"</h1>
        </header>
        {groups.is_empty().then(|| view! { <p class="empty">"No publications yet."</p> })}
        {groups
            .into_iter()
            .map(|(year, pubs)| view! {
                <section class="pub-year">
                    <h2>{year}</h2>
                    <PublicationList pubs />
                </section>
            })
            .collect_view()}
    }
}

#[component]
pub fn PublicationList(pubs: Vec<&'static Publication>) -> impl IntoView {
    view! {
        <ol class="pub-list">
            {pubs.into_iter().map(|p| view! { <PublicationItem publication=p /> }).collect_view()}
        </ol>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Panel {
    None,
    Abstract,
    Bibtex,
}

#[component]
fn PublicationItem(publication: &'static Publication) -> impl IntoView {
    let p = publication;
    let open = RwSignal::new(Panel::None);
    let toggle = move |panel: Panel| {
        open.update(|o| *o = if *o == panel { Panel::None } else { panel })
    };

    let authors = p
        .authors
        .iter()
        .enumerate()
        .map(|(i, a)| {
            view! {
                {(i > 0).then_some(", ")}
                <span class:me=*a == ABOUT.name>{*a}</span>
            }
        })
        .collect_view();

    let primary = p
        .url
        .map(str::to_owned)
        .or_else(|| p.doi.map(|d| format!("https://doi.org/{d}")))
        .or_else(|| p.arxiv.map(|a| format!("https://arxiv.org/abs/{a}")));
    let title = match primary {
        Some(href) => view! { <a href=href target="_blank" rel="noopener">{p.title}</a> }.into_any(),
        None => view! { <span>{p.title}</span> }.into_any(),
    };

    let ext = |href: String, label: &'static str| {
        view! { <a class="chip" href=href target="_blank" rel="noopener">{label}</a> }
    };

    view! {
        <li class="pub" id=p.slug>
            <div class="pub-title">{title}</div>
            <div class="pub-authors">{authors}</div>
            <div class="pub-venue"><em>{p.venue}</em>", " {p.year}</div>
            <div class="pub-actions">
                {(!p.html.is_empty()).then(|| view! {
                    <button
                        class="chip"
                        class:active=move || open.get() == Panel::Abstract
                        aria-expanded=move || (open.get() == Panel::Abstract).to_string()
                        on:click=move |_| toggle(Panel::Abstract)
                    >"Abstract"</button>
                })}
                {p.bibtex.map(|_| view! {
                    <button
                        class="chip"
                        class:active=move || open.get() == Panel::Bibtex
                        aria-expanded=move || (open.get() == Panel::Bibtex).to_string()
                        on:click=move |_| toggle(Panel::Bibtex)
                    >"BibTeX"</button>
                })}
                {p.pdf.map(|u| ext(u.to_owned(), "PDF"))}
                {p.doi.map(|d| ext(format!("https://doi.org/{d}"), "DOI"))}
                {p.arxiv.map(|a| ext(format!("https://arxiv.org/abs/{a}"), "arXiv"))}
            </div>
            <Show when=move || open.get() == Panel::Abstract>
                <div class="pub-panel"><Markdown html=p.html /></div>
            </Show>
            {p.bibtex.map(|bib| view! {
                <Show when=move || open.get() == Panel::Bibtex>
                    <div class="pub-panel bibtex">
                        <CopyButton text=bib />
                        <pre><code>{bib}</code></pre>
                    </div>
                </Show>
            })}
        </li>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CopyState {
    Idle,
    Copied,
    Failed,
}

#[component]
fn CopyButton(text: &'static str) -> impl IntoView {
    let state = RwSignal::new(CopyState::Idle);
    let copy = move |_| {
        let promise = window().navigator().clipboard().write_text(text);
        leptos::task::spawn_local(async move {
            let ok = JsFuture::from(promise).await.is_ok();
            // try_set: the component may have unmounted while we waited.
            state.try_set(if ok { CopyState::Copied } else { CopyState::Failed });
            set_timeout(move || _ = state.try_set(CopyState::Idle), Duration::from_millis(1500));
        });
    };
    view! {
        <button class="chip copy" on:click=copy>
            {move || match state.get() {
                CopyState::Idle => "Copy",
                CopyState::Copied => "Copied!",
                CopyState::Failed => "Copy failed",
            }}
        </button>
    }
}
