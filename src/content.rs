//! Site content, generated at build time from `content/` by `build/main.rs`.
//! Plenty of AI generated sludge here! :D

use rand::prelude::IndexedRandom;

pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

pub struct About {
    pub name: &'static str,
    pub taglines: &'static [&'static str],
    pub links: &'static [Link],
    pub html: &'static str,
}

pub struct Project {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub date: &'static str,
    pub tags: &'static [&'static str],
    pub featured: bool,
    pub repo: Option<&'static str>,
    pub url: Option<&'static str>,
    pub html: &'static str,
}

pub struct Publication {
    pub slug: &'static str,
    pub title: &'static str,
    pub authors: &'static [&'static str],
    pub venue: &'static str,
    pub year: u16,
    pub doi: Option<&'static str>,
    pub arxiv: Option<&'static str>,
    pub pdf: Option<&'static str>,
    pub url: Option<&'static str>,
    pub bibtex: Option<&'static str>,
    /// Rendered abstract.
    pub html: &'static str,
}

pub struct Post {
    pub slug: &'static str,
    pub title: &'static str,
    pub date: &'static str,
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    pub draft: bool,
    pub html: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/content.rs"));

pub fn project_by_slug(slug: &str) -> Option<&'static Project> {
    PROJECTS.iter().find(|p| p.slug == slug)
}

/// All distinct tags across `tag_sets`, sorted.
pub fn all_tags<'a>(tag_sets: impl Iterator<Item = &'a [&'static str]>) -> Vec<&'static str> {
    let mut tags: Vec<&'static str> = tag_sets.flatten().copied().collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

pub fn get_tagline(taglines_set: &'static [&'static str]) -> &'static str {
    let taglines: Vec<&'static str> = match taglines_set.len() {
        0 => vec!["add a tagline you bozo"],
        _ => taglines_set.to_vec(),
    };
    taglines.choose(&mut rand::rng()).expect("RNG not working!")
}

/// `2026-12-16` -> `Dec 16, 2026`. Falls back to the input if malformed.
pub fn pretty_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let mut parts = iso.splitn(3, '-');
    let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return iso.to_owned();
    };
    match (m.parse::<usize>(), d.parse::<u8>()) {
        (Ok(m @ 1..=12), Ok(d)) => format!("{} {d}, {y}", MONTHS[m - 1]),
        _ => iso.to_owned(),
    }
}

/// `<title>` text for a page.
pub fn page_title(page: &str) -> String {
    format!("{page} · {}", ABOUT.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates() {
        assert_eq!(pretty_date("2026-12-16"), "Dec 16, 2026");
        assert_eq!(pretty_date("2026-01-05"), "Jan 5, 2026");
        assert_eq!(pretty_date("bogus"), "bogus");
        assert_eq!(pretty_date("2026-13-01"), "2026-13-01");
    }

    #[test]
    fn collects_tags() {
        let a: &[&str] = &["rust", "wasm"];
        let b: &[&str] = &["math", "rust"];
        assert_eq!(all_tags([a, b].into_iter()), ["math", "rust", "wasm"]);
    }

    #[test]
    fn generated_content_is_consistent() {
        for p in PROJECTS {
            assert_eq!(project_by_slug(p.slug).map(|x| x.title), Some(p.title));
        }
        assert!(POSTS.windows(2).all(|w| w[0].date >= w[1].date));
        assert!(PUBLICATIONS.windows(2).all(|w| w[0].year >= w[1].year));
    }
}
