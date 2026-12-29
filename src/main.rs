use clap::{Parser, Subcommand};
use rust_markdown_static_site::builder::build_site;
use rust_markdown_static_site::config::SiteConfig;
use rust_markdown_static_site::scaffold::{init_site, new_post};
use rust_markdown_static_site::server::serve_dev;
use std::path::PathBuf;
use std::process::ExitCode;
use tracing::error;
use tracing_subscriber::EnvFilter;

/// Fast static site generator in Rust with Markdown, Tera templates, RSS, and live reload.
#[derive(Debug, Parser)]
#[command(name = "mdsite", version, about)]
struct Cli {
    /// Site root directory containing site.toml
    #[arg(short = 'r', long, default_value = ".", env = "SSG_ROOT")]
    root: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Scaffold a new starter site
    Init,
    /// Build the static site to output_dir
    Build {
        /// Include posts marked draft: true
        #[arg(long, default_value_t = false)]
        drafts: bool,
    },
    /// Build and serve with automatic rebuild + WebSocket live reload
    Serve {
        #[arg(long, default_value = "127.0.0.1", env = "SSG_HOST")]
        host: String,
        #[arg(short = 'p', long, default_value_t = 3000, env = "SSG_PORT")]
        port: u16,
        #[arg(long, default_value_t = false)]
        drafts: bool,
    },
    /// Create a new Markdown post with front matter
    New { title: String },
}

#[tokio::main]
async fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    let res = match cli.command {
        Commands::Init => init_site(&cli.root).map(|_| {
            println!("Initialized starter site in {}", cli.root.display());
        }),
        Commands::Build { drafts } => SiteConfig::load(&cli.root).and_then(|mut cfg| {
            if drafts {
                cfg.include_drafts = true;
            }
            let report = build_site(&cli.root, &cfg, false)?;
            println!(
                "Built {} posts, {} tag archives, {} static files in {} ms -> {}",
                report.posts_built,
                report.tags_built,
                report.static_files_copied,
                report.elapsed_ms,
                cli.root.join(&cfg.output_dir).display()
            );
            Ok(())
        }),
        Commands::Serve { host, port, drafts } => match SiteConfig::load(&cli.root) {
            Ok(mut cfg) => {
                if drafts {
                    cfg.include_drafts = true;
                }
                serve_dev(cli.root, cfg, &host, port).await
            }
            Err(e) => Err(e),
        },
        Commands::New { title } => new_post(&cli.root, &title).map(|p| {
            println!("Created {}", p.display());
        }),
    };

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            error!(error = %e, "command failed");
            ExitCode::FAILURE
        }
    }
}
