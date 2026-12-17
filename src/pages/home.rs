use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::markdown::Markdown;
use crate::content::{ABOUT, POSTS, PROJECTS, PUBLICATIONS};
use crate::pages::blog::PostList;
use crate::pages::projects::ProjectCard;
use crate::pages::publications::PublicationList;

const PREVIEW: usize = 3;

#[component]
pub fn HomePage() -> impl IntoView {
    let featured: Vec<_> = PROJECTS.iter().filter(|p| p.featured).take(PREVIEW).collect();
    let featured = if featured.is_empty() {
        PROJECTS.iter().take(PREVIEW).collect()
    } else {
        featured
    };
    let posts: Vec<_> = POSTS.iter().take(PREVIEW).collect();
    let pubs: Vec<_> = PUBLICATIONS.iter().take(PREVIEW).collect();

    view! {
        <Title text=ABOUT.name />
        <section class="hero">
            <h1>{ABOUT.name}</h1>
            <p class="tagline">{crate::content::get_tagline(ABOUT.taglines)}</p>
            <Markdown html=ABOUT.html />
            <ul class="hero-links">
                {ABOUT
                    .links
                    .iter()
                    .map(|l| view! { <li><a href=l.url target="_blank" rel="noopener">{l.label}</a></li> })
                    .collect_view()}
            </ul>
        </section>

        {(!featured.is_empty()).then(|| view! {
            <HomeSection title="Projects" more="/projects">
                <div class="cards">
                    {featured.into_iter().map(|p| view! { <ProjectCard project=p /> }).collect_view()}
                </div>
            </HomeSection>
        })}

        {(!pubs.is_empty()).then(|| view! {
            <HomeSection title="Recent publications" more="/publications">
                <PublicationList pubs />
            </HomeSection>
        })}

        {(!posts.is_empty()).then(|| view! {
            <HomeSection title="Latest posts" more="/blog">
                <PostList posts />
            </HomeSection>
        })}
    }
}

#[component]
fn HomeSection(title: &'static str, more: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="home-section">
            <div class="section-head">
                <h2>{title}</h2>
                <a href=more>"View all →"</a>
            </div>
            {children()}
        </section>
    }
}
