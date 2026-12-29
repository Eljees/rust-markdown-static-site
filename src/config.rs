use crate::error::{Result, SiteError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Site configuration loaded from site.toml with optional environment overrides.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteConfig {
    pub title: String,
    pub base_url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default = "default_content_dir")]
    pub content_dir: PathBuf,
    #[serde(default = "default_templates_dir")]
    pub templates_dir: PathBuf,
    #[serde(default = "default_static_dir")]
    pub static_dir: PathBuf,
    #[serde(default = "default_output_dir")]
    pub output_dir: PathBuf,
    #[serde(default)]
    pub include_drafts: bool,
}

fn default_author() -> String {
    "Anonymous".to_string()
}
fn default_content_dir() -> PathBuf {
    PathBuf::from("content")
}
fn default_templates_dir() -> PathBuf {
    PathBuf::from("templates")
}
fn default_static_dir() -> PathBuf {
    PathBuf::from("static")
}
fn default_output_dir() -> PathBuf {
    PathBuf::from("public")
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            title: "My Rust Static Site".to_string(),
            base_url: "https://example.com".to_string(),
            description: "Built with rust-markdown-static-site".to_string(),
            author: default_author(),
            content_dir: default_content_dir(),
            templates_dir: default_templates_dir(),
            static_dir: default_static_dir(),
            output_dir: default_output_dir(),
            include_drafts: false,
        }
    }
}

impl SiteConfig {
    /// Load site.toml from root and apply SSG_* environment variable overrides.
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("site.toml");
        let mut cfg = if path.exists() {
            let raw = std::fs::read_to_string(&path)?;
            toml::from_str::<SiteConfig>(&raw)
                .map_err(|e| SiteError::Config(format!("failed to parse site.toml: {e}")))?
        } else {
            SiteConfig::default()
        };

        if let Ok(url) = std::env::var("SSG_BASE_URL") {
            if !url.trim().is_empty() {
                cfg.base_url = url.trim_end_matches('/').to_string();
            }
        }
        if let Ok(out) = std::env::var("SSG_OUTPUT_DIR") {
            if !out.trim().is_empty() {
                cfg.output_dir = PathBuf::from(out);
            }
        }
        if let Ok(drafts) = std::env::var("SSG_INCLUDE_DRAFTS") {
            cfg.include_drafts = drafts == "1" || drafts.eq_ignore_ascii_case("true");
        }
        cfg.base_url = cfg.base_url.trim_end_matches('/').to_string();
        Ok(cfg)
    }
}
