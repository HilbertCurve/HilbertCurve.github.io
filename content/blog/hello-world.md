+++
title = "Hello, world"
date = 2026-12-16
summary = "The first post on the new site, and how posts are written."
tags = ["meta"]
draft = true
+++
I'm gonna use this as faux-documentation.

Posts live in `content/blog/` as Markdown files; the file name becomes the URL,
so this one is at `/blog/hello-world`.

Title stuff goes between `+++` lines at the top of the file:

```toml
title = "Hello, world"
date = 2026-12-16
summary = "Shown in the post list."
tags = ["meta"]
draft = true   # optional: hidden from release builds
```

Markdown features like tables, footnotes[^1], and ~~strikethrough~~ work.

| Section      | Folder                  |
|--------------|-------------------------|
| Projects     | `content/projects`      |
| Publications | `content/publications`  |
| Blog         | `content/blog`          |

[^1]: Like this one.
