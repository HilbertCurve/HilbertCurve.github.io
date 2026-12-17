//! Front-matter parsing and markdown rendering for `content/`.
//!
//! Used by the build script (`build/main.rs`) and compiled into `cargo test`
//! via `src/main.rs`, so the logic here is tested on the host.

use pulldown_cmark::{Options, Parser, html};
use serde::Deserialize;
use serde::de::DeserializeOwned;

const DELIM: &str = "+++";

/// A parsed content file: its slug (file stem), front matter, and rendered body.
#[derive(Debug)]
pub struct Doc<M> {
    pub slug: String,
    pub meta: M,
    pub html: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AboutMeta {
    pub name: String,
    #[serde(default)]
    pub taglines: Vec<String>,
    #[serde(default)]
    pub links: Vec<Link>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectMeta {
    pub title: String,
    pub summary: String,
    pub date: DateField,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub featured: bool,
    pub repo: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicationMeta {
    pub title: String,
    pub authors: Vec<String>,
    pub venue: String,
    pub year: u16,
    pub doi: Option<String>,
    pub arxiv: Option<String>,
    pub pdf: Option<String>,
    pub url: Option<String>,
    pub bibtex: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PostMeta {
    pub title: String,
    pub date: DateField,
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub draft: bool,
}

/// Accepts both `date = 2026-12-16` (TOML date) and `date = "2026-12-16"`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum DateField {
    Toml(toml::value::Datetime),
    Text(String),
}

impl DateField {
    /// Normalizes to `YYYY-MM-DD`, rejecting anything else.
    pub fn to_iso(&self) -> Result<String, String> {
        let s = match self {
            DateField::Toml(d) => d.to_string(),
            DateField::Text(s) => s.clone(),
        };
        let b = s.as_bytes();
        let ok = b.len() == 10
            && b[4] == b'-'
            && b[7] == b'-'
            && b.iter()
                .enumerate()
                .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
        if ok {
            Ok(s)
        } else {
            Err(format!("date `{s}` must be YYYY-MM-DD"))
        }
    }
}

/// Splits `+++\n<toml>\n+++\n<markdown>` into its two halves.
pub fn split_front_matter(src: &str) -> Result<(&str, &str), String> {
    let src = src.trim_start_matches('\u{feff}');
    let rest = src
        .strip_prefix(DELIM)
        .and_then(|r| r.strip_prefix('\n').or_else(|| r.strip_prefix("\r\n")))
        .ok_or("file must start with a `+++` front-matter line")?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == DELIM {
            return Ok((&rest[..offset], &rest[offset + line.len()..]));
        }
        offset += line.len();
    }
    Err("front matter is missing its closing `+++` line".into())
}

pub fn render_markdown(md: &str) -> String {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_SMART_PUNCTUATION
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let mut out = String::new();
    html::push_html(&mut out, Parser::new_ext(md, opts));
    out
}

pub fn parse_doc<M: DeserializeOwned>(slug: &str, src: &str) -> Result<Doc<M>, String> {
    let (front, body) = split_front_matter(src)?;
    let meta = toml::from_str(front).map_err(|e| format!("invalid front matter: {e}"))?;
    Ok(Doc {
        slug: slug.to_owned(),
        meta,
        html: render_markdown(body),
    })
}

/// Slugs become URL path segments, so keep them to a safe character set.
pub fn validate_slug(slug: &str) -> Result<(), String> {
    let ok = !slug.is_empty()
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "file name `{slug}` must use only lowercase letters, digits, `-` and `_`"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POST: &str = "+++\ntitle = \"Hi\"\ndate = 2026-01-02\nsummary = \"s\"\ntags = [\"a\"]\n+++\n# Heading\n\nBody with *emphasis*.\n";

    #[test]
    fn splits_front_matter() {
        let (front, body) = split_front_matter(POST).unwrap();
        assert!(front.starts_with("title"));
        assert!(body.starts_with("# Heading"));
    }

    #[test]
    fn rejects_missing_front_matter() {
        assert!(split_front_matter("# no front matter").is_err());
        assert!(split_front_matter("+++\ntitle = \"x\"\n").is_err());
    }

    #[test]
    fn handles_crlf() {
        let src = "+++\r\ntitle = \"x\"\r\n+++\r\nbody";
        let (front, body) = split_front_matter(src).unwrap();
        assert_eq!(front, "title = \"x\"\r\n");
        assert_eq!(body, "body");
    }

    #[test]
    fn parses_post() {
        let doc: Doc<PostMeta> = parse_doc("hi", POST).unwrap();
        assert_eq!(doc.meta.title, "Hi");
        assert_eq!(doc.meta.date.to_iso().unwrap(), "2026-01-02");
        assert!(!doc.meta.draft);
        assert!(doc.html.contains("<h1>Heading</h1>"));
        assert!(doc.html.contains("<em>emphasis</em>"));
    }

    #[test]
    fn rejects_unknown_fields() {
        let src = "+++\ntitle = \"x\"\ndate = 2026-01-02\nsummary = \"s\"\ntypo = 1\n+++\n";
        assert!(parse_doc::<PostMeta>("x", src).is_err());
    }

    #[test]
    fn date_formats() {
        assert_eq!(
            DateField::Text("2026-12-16".into()).to_iso().unwrap(),
            "2026-12-16"
        );
        assert!(DateField::Text("Dec 16".into()).to_iso().is_err());
        assert!(DateField::Text("2026-1-16".into()).to_iso().is_err());
    }

    #[test]
    fn slugs() {
        assert!(validate_slug("hello-world_2").is_ok());
        assert!(validate_slug("Hello").is_err());
        assert!(validate_slug("a b").is_err());
        assert!(validate_slug("").is_err());
    }
}
