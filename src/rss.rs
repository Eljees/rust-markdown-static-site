use crate::builder::Post;
use crate::config::SiteConfig;
use chrono::NaiveTime;
use std::fmt::Write;

/// Generate a standards-compliant RSS 2.0 XML feed.
pub fn generate_rss(site: &SiteConfig, posts: &[Post]) -> String {
    let mut xml = String::new();
    let _ = writeln!(xml, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(xml, r#"<rss version="2.0">"#);
    let _ = writeln!(xml, "  <channel>");
    let _ = writeln!(xml, "    <title>{}</title>", xml_escape(&site.title));
    let _ = writeln!(xml, "    <link>{}/</link>", xml_escape(&site.base_url));
    let _ = writeln!(
        xml,
        "    <description>{}</description>",
        xml_escape(&site.description)
    );

    for post in posts.iter().take(25) {
        let link = format!("{}/posts/{}/", site.base_url, post.slug);
        let _ = writeln!(xml, "    <item>");
        let _ = writeln!(xml, "      <title>{}</title>", xml_escape(&post.title));
        let _ = writeln!(xml, "      <link>{}</link>", xml_escape(&link));
        let _ = writeln!(xml, "      <guid>{}</guid>", xml_escape(&link));
        if let Some(date) = post.date {
            let dt = date
                .and_time(NaiveTime::from_hms_opt(0, 0, 0).unwrap())
                .and_utc();
            let _ = writeln!(xml, "      <pubDate>{}</pubDate>", dt.to_rfc2822());
        }
        if let Some(ref summary) = post.summary {
            let _ = writeln!(
                xml,
                "      <description>{}</description>",
                xml_escape(summary)
            );
        }
        let _ = writeln!(xml, "    </item>");
    }

    let _ = writeln!(xml, "  </channel>");
    let _ = writeln!(xml, "</rss>");
    xml
}

/// Generate a sitemap.xml listing the homepage, all posts, and tag archive pages.
pub fn generate_sitemap(site: &SiteConfig, posts: &[Post], tags: &[String]) -> String {
    let mut xml = String::new();
    let _ = writeln!(xml, r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    let _ = writeln!(
        xml,
        r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#
    );
    let _ = writeln!(
        xml,
        "  <url><loc>{}/</loc></url>",
        xml_escape(&site.base_url)
    );
    for post in posts {
        let _ = writeln!(
            xml,
            "  <url><loc>{}/posts/{}/</loc></url>",
            xml_escape(&site.base_url),
            xml_escape(&post.slug)
        );
    }
    for tag in tags {
        let _ = writeln!(
            xml,
            "  <url><loc>{}/tags/{}/</loc></url>",
            xml_escape(&site.base_url),
            xml_escape(tag)
        );
    }
    let _ = writeln!(xml, "</urlset>");
    xml
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
