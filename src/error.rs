use thiserror::Error;

/// Errors returned by the static site generator.
#[derive(Debug, Error)]
pub enum SiteError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("configuration error: {0}")]
    Config(String),

    #[error("front matter parse error in {file}: {message}")]
    FrontMatter { file: String, message: String },

    #[error("template error: {0}")]
    Template(#[from] tera::Error),

    #[error("directory traversal error: {0}")]
    WalkDir(#[from] walkdir::Error),

    #[error("file watcher error: {0}")]
    Watch(#[from] notify::Error),
}

pub type Result<T> = std::result::Result<T, SiteError>;
