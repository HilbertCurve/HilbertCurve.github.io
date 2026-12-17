use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

use crate::components::markdown::Markdown;
use crate::components::tags::{TagFilter, TagList, use_tag_filter};
use crate::content::{POSTS, Post, all_tags, page_title, pretty_date};
use crate::pages::not_found::NotFound;

#[component]
pub fn BlogPage() -> impl IntoView {
    let active = use_tag_filter();
    let tags = all_tags(POSTS.iter().map(|p| p.tags));

    let list = move || {
        let tag = active.get();
        let shown: Vec<_> = POSTS
            .iter()
            .filter(|p| tag.as_deref().is_none_or(|t| p.tags.contains(&t)))
            .collect();
        if shown.is_empty() {
            view! { <p class="empty">"No posts here yet."</p> }.into_any()
        } else {
            view! { <PostList posts=shown /> }.into_any()
        }
    };

    view! {
        <Title text=page_title("Blog") />
        <header class="page-header">
            <h1>"Blog"</h1>
            <TagFilter tags base="/blog" active />
        </header>
        {list}
    }
}

#[component]
pub fn PostList(posts: Vec<&'static Post>) -> impl IntoView {
    view! {
        <ul class="post-list">
            {posts
                .into_iter()
                .map(|p| view! {
                    <li>
                        <time datetime=p.date>{pretty_date(p.date)}</time>
                        <div>
                            <a class="post-title" href=format!("/blog/{}", p.slug)>{p.title}</a>
                            {p.draft.then(|| view! { <span class="badge">"draft"</span> })}
                            <p class="summary">{p.summary}</p>
                        </div>
                    </li>
                })
                .collect_view()}
        </ul>
    }
}

#[component]
pub fn PostPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let slug = params.read().get("slug");
        let Some(i) = slug.and_then(|s| POSTS.iter().position(|p| p.slug == s)) else {
            return view! { <NotFound /> }.into_any();
        };
        let p = &POSTS[i];
        // POSTS is newest-first.
        let newer = i.checked_sub(1).map(|j| &POSTS[j]);
        let older = POSTS.get(i + 1);
        view! {
            <Title text=page_title(p.title) />
            <article class="entry">
                <a class="back" href="/blog">"← All posts"</a>
                <h1>{p.title}</h1>
                <p class="meta">
                    <time datetime=p.date>{pretty_date(p.date)}</time>
                    {p.draft.then(|| view! { " " <span class="badge">"draft"</span> })}
                </p>
                <TagList tags=p.tags base="/blog" />
                <Markdown html=p.html />
            </article>
            {(older.is_some() || newer.is_some()).then(|| view! {
                <nav class="post-nav">
                    <span>{older.map(|o| view! { <a href=format!("/blog/{}", o.slug)>"← " {o.title}</a> })}</span>
                    <span>{newer.map(|n| view! { <a href=format!("/blog/{}", n.slug)>{n.title} " →"</a> })}</span>
                </nav>
            })}
        }
        .into_any()
    }
}
