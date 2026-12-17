use leptos::prelude::*;
use leptos_router::hooks::use_query_map;

/// The `?tag=` query parameter, if any.
pub fn use_tag_filter() -> Memo<Option<String>> {
    let query = use_query_map();
    Memo::new(move |_| query.read().get("tag").filter(|t| !t.is_empty()))
}

/// Tags on a single item, each linking to `base?tag=<tag>`.
#[component]
pub fn TagList(tags: &'static [&'static str], base: &'static str) -> impl IntoView {
    view! {
        <ul class="tags">
            {tags
                .iter()
                .map(|t| view! { <li><a class="tag" href=tag_href(base, t)>{*t}</a></li> })
                .collect_view()}
        </ul>
    }
}

/// "All" plus every tag, highlighting the active filter.
#[component]
pub fn TagFilter(
    tags: Vec<&'static str>,
    base: &'static str,
    active: Memo<Option<String>>,
) -> impl IntoView {
    if tags.is_empty() {
        return None;
    }
    let class = move |tag: Option<&'static str>| {
        let on = active.with(|a| a.as_deref() == tag);
        if on { "tag active" } else { "tag" }
    };
    Some(view! {
        <nav class="tag-filter" aria-label="Filter by tag">
            <a class=move || class(None) href=base data-noscroll="">"All"</a>
            {tags
                .into_iter()
                .map(|t| view! { <a class=move || class(Some(t)) href=tag_href(base, t) data-noscroll="">{t}</a> })
                .collect_view()}
        </nav>
    })
}

/// `base?tag=<tag>` with the tag percent-encoded.
pub fn tag_href(base: &str, tag: &str) -> String {
    let mut out = format!("{base}?tag=");
    for b in tag.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn encodes_tags() {
        assert_eq!(super::tag_href("/blog", "rust"), "/blog?tag=rust");
        assert_eq!(super::tag_href("/blog", "c++ & ml"), "/blog?tag=c%2B%2B%20%26%20ml");
    }
}
