use crate::error::{Result, SiteError};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Parsed YAML (---) or TOML (+++) front matter metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontMatter {
    pub title: String,
    #[serde(default)]
    pub date: Option<NaiveDate>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub template: Option<String>,
}

/// Split raw Markdown file into (FrontMatter, markdown_body).
pub fn parse_front_matter(raw: &str, file_label: &str) -> Result<(FrontMatter, String)> {
    let trimmed = raw.trim_start_matches('\u{feff}');

    if let Some(rest) = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"))
    {
        if let Some((fm_str, body)) = split_delimiter(rest, "---") {
            let fm: FrontMatter =
                serde_yaml::from_str(fm_str).map_err(|e| SiteError::FrontMatter {
                    file: file_label.to_string(),
                    message: e.to_string(),
                })?;
            return Ok((fm, body.to_string()));
        }
    }

    if let Some(rest) = trimmed
        .strip_prefix("+++\n")
        .or_else(|| trimmed.strip_prefix("+++\r\n"))
    {
        if let Some((fm_str, body)) = split_delimiter(rest, "+++") {
            let fm: FrontMatter = toml::from_str(fm_str).map_err(|e| SiteError::FrontMatter {
                file: file_label.to_string(),
                message: e.to_string(),
            })?;
            return Ok((fm, body.to_string()));
        }
    }

    // Fallback: derive title from first H1 or filename
    let title = trimmed
        .lines()
        .find_map(|l| l.strip_prefix("# ").map(|s| s.trim().to_string()))
        .unwrap_or_else(|| file_label.to_string());

    Ok((
        FrontMatter {
            title,
            date: None,
            tags: Vec::new(),
            draft: false,
            summary: None,
            slug: None,
            template: None,
        },
        trimmed.to_string(),
    ))
}

fn split_delimiter<'a>(input: &'a str, delim: &str) -> Option<(&'a str, &'a str)> {
    let mut offset = 0usize;
    for line in input.split_inclusive('\n') {
        if line.trim() == delim {
            let fm = &input[..offset];
            let body = &input[offset + line.len()..];
            return Some((fm, body));
        }
        offset += line.len();
    }
    None
}

/// Convert a title or filename into a URL-safe slug.
pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_yaml_and_toml_front_matter() {
        let yaml_doc =
            "---\ntitle: Hello Rust\ndate: 2026-12-29\ntags: [rust, ssg]\n---\n# Body\nText";
        let (fm, body) = parse_front_matter(yaml_doc, "hello.md").unwrap();
        assert_eq!(fm.title, "Hello Rust");
        assert_eq!(fm.tags, vec!["rust", "ssg"]);
        assert!(body.contains("# Body"));

        let toml_doc = "+++\ntitle = \"TOML Post\"\ndraft = true\n+++\nContent here";
        let (fm2, body2) = parse_front_matter(toml_doc, "toml.md").unwrap();
        assert_eq!(fm2.title, "TOML Post");
        assert!(fm2.draft);
        assert_eq!(body2.trim(), "Content here");
    }

    #[test]
    fn slugifies_titles_cleanly() {
        assert_eq!(
            slugify("Building Fast Rust CLIs!"),
            "building-fast-rust-clis"
        );
    }
}
