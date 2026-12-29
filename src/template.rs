use crate::error::Result;
use std::path::Path;
use tera::Tera;
use walkdir::WalkDir;

const DEFAULT_BASE: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>{% block title %}{{ site.title }}{% endblock title %}</title>
  <meta name="description" content="{{ site.description }}" />
  <link rel="alternate" type="application/rss+xml" title="{{ site.title }}" href="/rss.xml" />
  <link rel="stylesheet" href="/style.css" />
</head>
<body>
  <header class="site-header">
    <a class="brand" href="/">{{ site.title }}</a>
    <nav><a href="/">Home</a> <a href="/rss.xml">RSS</a></nav>
  </header>
  <main class="container">
    {% block content %}{% endblock content %}
  </main>
  <footer class="site-footer">
    <p>&copy; {{ site.author }} &middot; Built with rust-markdown-static-site</p>
  </footer>
</body>
</html>"#;

const DEFAULT_INDEX: &str = r#"{% extends "base.html" %}
{% block content %}
<section class="hero">
  <h1>{{ site.title }}</h1>
  <p>{{ site.description }}</p>
</section>
<section class="post-list">
  {% for post in posts %}
  <article class="post-card">
    <h2><a href="/posts/{{ post.slug }}/">{{ post.title }}</a></h2>
    <div class="meta">
      {% if post.date %}{{ post.date }} &middot; {% endif %}{{ post.reading_time_mins }} min read
      {% for tag in post.tags %} <a class="tag" href="/tags/{{ tag }}/">#{{ tag }}</a>{% endfor %}
    </div>
    {% if post.summary %}<p>{{ post.summary }}</p>{% endif %}
  </article>
  {% endfor %}
</section>
{% endblock content %}"#;

const DEFAULT_POST: &str = r##"{% extends "base.html" %}
{% block title %}{{ post.title }} | {{ site.title }}{% endblock title %}
{% block content %}
<article class="post">
  <h1>{{ post.title }}</h1>
  <div class="meta">
    {% if post.date %}{{ post.date }} &middot; {% endif %}{{ post.reading_time_mins }} min read
    {% for tag in post.tags %} <a class="tag" href="/tags/{{ tag }}/">#{{ tag }}</a>{% endfor %}
  </div>
  {% if post.toc | length > 1 %}
  <aside class="toc">
    <strong>Contents</strong>
    <ul>
      {% for item in post.toc %}
      <li><a href="#{{ item.id }}">{{ item.text }}</a></li>
      {% endfor %}
    </ul>
  </aside>
  {% endif %}
  <div class="content">{{ post.html | safe }}</div>
</article>
{% endblock content %}"##;

const DEFAULT_TAG: &str = r#"{% extends "base.html" %}
{% block title %}Tag: #{{ tag }} | {{ site.title }}{% endblock title %}
{% block content %}
<h1>Tag: #{{ tag }}</h1>
<ul class="tag-posts">
  {% for post in posts %}
  <li><a href="/posts/{{ post.slug }}/">{{ post.title }}</a>{% if post.date %} ({{ post.date }}){% endif %}</li>
  {% endfor %}
</ul>
{% endblock content %}"#;

/// Load built-in Tera templates and overlay any user-supplied templates from templates_dir.
pub fn load_templates(templates_dir: &Path) -> Result<Tera> {
    let mut tera = Tera::default();
    tera.add_raw_templates(vec![
        ("base.html", DEFAULT_BASE),
        ("index.html", DEFAULT_INDEX),
        ("post.html", DEFAULT_POST),
        ("tag.html", DEFAULT_TAG),
    ])?;

    if templates_dir.exists() {
        for entry in WalkDir::new(templates_dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(templates_dir)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                let content = std::fs::read_to_string(entry.path())?;
                tera.add_raw_template(&rel, &content)?;
            }
        }
    }
    Ok(tera)
}
