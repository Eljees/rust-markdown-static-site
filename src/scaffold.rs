use crate::error::Result;
use chrono::Local;
use std::path::Path;

const SAMPLE_CONFIG: &str = r#"title = "Safiq's Engineering Notes"
base_url = "https://example.com"
description = "Fast static sites built with Rust, Markdown, and Tera."
author = "MD. Safiqul Islam Sumon"
content_dir = "content"
templates_dir = "templates"
static_dir = "static"
output_dir = "public"
include_drafts = false
"#;

const SAMPLE_POST: &str = r#"---
title: Welcome to mdsite
date: 2026-12-29
tags: [rust, static-site, markdown]
summary: A quick tour of front matter, GFM tables, automatic TOC, and live reload.
---

# Welcome to mdsite

Write posts in **GitHub-Flavored Markdown** with YAML or TOML front matter.

## Features

| Feature | Supported |
| --- | --- |
| YAML & TOML Front Matter | Yes |
| Automatic Heading Anchors & TOC | Yes |
| RSS 2.0 & Sitemap XML | Yes |
| Live-Reload Dev Server | Yes |

## Next Steps

Run `mdsite serve` to preview changes in real time.
"#;

const SAMPLE_CSS: &str = r#"body {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
  margin: 0;
  background: #0f172a;
  color: #e2e8f0;
  line-height: 1.7;
}
a { color: #38bdf8; text-decoration: none; }
a:hover { text-decoration: underline; }
.site-header, .site-footer { max-width: 780px; margin: 0 auto; padding: 1.25rem 1.5rem; display: flex; justify-content: space-between; align-items: center; }
.brand { font-weight: 700; font-size: 1.15rem; color: #f8fafc; }
.container { max-width: 780px; margin: 0 auto; padding: 1rem 1.5rem 3rem; }
.post-card { background: #1e293b; border: 1px solid #334155; border-radius: 10px; padding: 1.2rem; margin-bottom: 1rem; }
.meta { color: #94a3b8; font-size: 0.9rem; margin-bottom: 0.5rem; }
.tag { background: #334155; color: #e2e8f0; padding: 0.1rem 0.45rem; border-radius: 999px; font-size: 0.8rem; margin-left: 0.25rem; }
.toc { background: #1e293b; border-left: 3px solid #38bdf8; padding: 0.8rem 1.2rem; margin: 1.2rem 0; border-radius: 6px; }
table { border-collapse: collapse; width: 100%; margin: 1rem 0; }
th, td { border: 1px solid #334155; padding: 0.5rem 0.75rem; text-align: left; }
"#;

/// Scaffold a ready-to-build starter site in root.
pub fn init_site(root: &Path) -> Result<()> {
    std::fs::create_dir_all(root.join("content"))?;
    std::fs::create_dir_all(root.join("templates"))?;
    std::fs::create_dir_all(root.join("static"))?;

    std::fs::write(root.join("site.toml"), SAMPLE_CONFIG)?;
    std::fs::write(root.join("content/welcome.md"), SAMPLE_POST)?;
    std::fs::write(root.join("static/style.css"), SAMPLE_CSS)?;
    Ok(())
}

/// Create a new Markdown post skeleton under content/.
pub fn new_post(root: &Path, title: &str) -> Result<std::path::PathBuf> {
    let slug = crate::frontmatter::slugify(title);
    let today = Local::now().format("%Y-%m-%d");
    let dir = root.join("content");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{slug}.md"));
    let body = format!(
        "---\ntitle: {title}\ndate: {today}\ntags: [general]\ndraft: true\nsummary: \"\"\n---\n\n# {title}\n\nStart writing here...\n"
    );
    std::fs::write(&path, body)?;
    Ok(path)
}
