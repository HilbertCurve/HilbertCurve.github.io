use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

use crate::components::markdown::Markdown;
use crate::components::tags::{TagFilter, TagList, use_tag_filter};
use crate::content::{PROJECTS, Project, all_tags, page_title, pretty_date, project_by_slug};
use crate::pages::not_found::NotFound;

#[component]
pub fn ProjectsPage() -> impl IntoView {
    let active = use_tag_filter();
    let tags = all_tags(PROJECTS.iter().map(|p| p.tags));

    let cards = move || {
        let tag = active.get();
        let shown: Vec<_> = PROJECTS
            .iter()
            .filter(|p| tag.as_deref().is_none_or(|t| p.tags.contains(&t)))
            .collect();
        if shown.is_empty() {
            view! { <p class="empty">"No projects here yet."</p> }.into_any()
        } else {
            view! {
                <div class="cards">
                    {shown.into_iter().map(|p| view! { <ProjectCard project=p /> }).collect_view()}
                </div>
            }
            .into_any()
        }
    };

    view! {
        <Title text=page_title("Projects") />
        <header class="page-header">
            <h1>"Projects"</h1>
            <TagFilter tags base="/projects" active />
        </header>
        {cards}
    }
}

#[component]
pub fn ProjectCard(project: &'static Project) -> impl IntoView {
    let p = project;
    view! {
        <article class="card">
            <h3><a href=format!("/projects/{}", p.slug)>{p.title}</a></h3>
            <p>{p.summary}</p>
            <TagList tags=p.tags base="/projects" />
        </article>
    }
}

#[component]
pub fn ProjectPage() -> impl IntoView {
    let params = use_params_map();
    move || match params.read().get("slug").and_then(|s| project_by_slug(&s)) {
        None => view! { <NotFound /> }.into_any(),
        Some(p) => view! {
            <Title text=page_title(p.title) />
            <article class="entry">
                <a class="back" href="/projects">"← All projects"</a>
                <h1>{p.title}</h1>
                <p class="meta">
                    <time datetime=p.date>{pretty_date(p.date)}</time>
                    {p.repo.map(|r| view! { " · " <a href=r target="_blank" rel="noopener">"Source"</a> })}
                    {p.url.map(|u| view! { " · " <a href=u target="_blank" rel="noopener">"Website"</a> })}
                </p>
                <TagList tags=p.tags base="/projects" />
                <Markdown html=p.html />
            </article>
        }
        .into_any(),
    }
}
