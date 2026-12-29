use crate::frontmatter::slugify;
use pulldown_cmark::{html, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::Serialize;

/// Heading entry extracted for an automatic Table of Contents.
#[derive(Debug, Clone, Serialize)]
pub struct TocItem {
    pub level: u8,
    pub id: String,
    pub text: String,
}

/// Rendered HTML plus extracted metadata.
#[derive(Debug, Clone)]
pub struct RenderedMarkdown {
    pub html: String,
    pub toc: Vec<TocItem>,
    pub word_count: usize,
    pub reading_time_mins: usize,
}

/// Render GFM Markdown to HTML with heading anchors, TOC extraction, and reading time.
pub fn render_markdown(input: &str) -> RenderedMarkdown {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let word_count = input.split_whitespace().count();
    let reading_time_mins = (word_count.div_ceil(200)).max(1);

    let raw_events: Vec<Event> = Parser::new_ext(input, opts).collect();
    let mut toc = Vec::new();
    let mut transformed: Vec<Event> = Vec::with_capacity(raw_events.len());

    let mut i = 0;
    while i < raw_events.len() {
        if let Event::Start(Tag::Heading { level, .. }) = &raw_events[i] {
            let lvl = heading_level_num(*level);
            let mut heading_text = String::new();
            let mut j = i + 1;
            while j < raw_events.len() {
                match &raw_events[j] {
                    Event::End(TagEnd::Heading(_)) => break,
                    Event::Text(t) | Event::Code(t) => heading_text.push_str(t),
                    _ => {}
                }
                j += 1;
            }
            let id = slugify(&heading_text);
            toc.push(TocItem {
                level: lvl,
                id: id.clone(),
                text: heading_text.clone(),
            });
            transformed.push(Event::Html(format!("<h{lvl} id=\"{id}\">").into()));
            for ev in &raw_events[i + 1..j] {
                transformed.push(ev.clone());
            }
            transformed.push(Event::Html(format!("</h{lvl}>").into()));
            i = j + 1;
        } else {
            transformed.push(raw_events[i].clone());
            i += 1;
        }
    }

    let mut html_out = String::new();
    html::push_html(&mut html_out, transformed.into_iter());

    RenderedMarkdown {
        html: html_out,
        toc,
        word_count,
        reading_time_mins,
    }
}

fn heading_level_num(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_gfm_tables_heading_anchors_and_toc() {
        let md = "# Intro\n\n## Architecture Overview\n\n| A | B |\n|---|---|\n| 1 | 2 |\n";
        let rendered = render_markdown(md);
        assert!(rendered.html.contains(r#"<h2 id="architecture-overview">"#));
        assert!(rendered.html.contains("<table>"));
        assert_eq!(rendered.toc.len(), 2);
        assert_eq!(rendered.toc[1].id, "architecture-overview");
        assert!(rendered.reading_time_mins >= 1);
    }
}
