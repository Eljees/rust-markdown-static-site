use crate::builder::build_site;
use crate::config::SiteConfig;
use crate::error::Result;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tower_http::services::ServeDir;
use tracing::{error, info};

#[derive(Clone)]
struct DevState {
    reload_tx: broadcast::Sender<()>,
}

/// Build an Axum router serving static output plus the /__livereload WebSocket endpoint.
pub fn build_dev_router(output_dir: &Path, reload_tx: broadcast::Sender<()>) -> Router {
    let state = Arc::new(DevState { reload_tx });
    Router::new()
        .route("/__livereload", get(ws_livereload))
        .with_state(state)
        .fallback_service(ServeDir::new(output_dir))
}

async fn ws_livereload(
    ws: WebSocketUpgrade,
    State(state): State<Arc<DevState>>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_reload_socket(socket, state.reload_tx.subscribe()))
}

async fn handle_reload_socket(mut socket: WebSocket, mut rx: broadcast::Receiver<()>) {
    while rx.recv().await.is_ok() {
        if socket
            .send(Message::Text("reload".to_string()))
            .await
            .is_err()
        {
            break;
        }
    }
}

/// Start the live-reload development server and file watcher.
pub async fn serve_dev(root: PathBuf, site: SiteConfig, host: &str, port: u16) -> Result<()> {
    build_site(&root, &site, true)?;

    let (reload_tx, _) = broadcast::channel::<()>(32);
    let watch_tx = reload_tx.clone();
    let watch_root = root.clone();
    let watch_site = site.clone();

    let (fs_tx, mut fs_rx) = tokio::sync::mpsc::channel::<()>(16);
    let mut watcher: RecommendedWatcher =
        notify::recommended_watcher(move |res: notify::Result<Event>| {
            if let Ok(event) = res {
                if event.kind.is_modify() || event.kind.is_create() || event.kind.is_remove() {
                    let _ = fs_tx.try_send(());
                }
            }
        })?;

    for sub in [&site.content_dir, &site.templates_dir, &site.static_dir] {
        let p = root.join(sub);
        if p.exists() {
            watcher.watch(&p, RecursiveMode::Recursive)?;
        }
    }
    let cfg_path = root.join("site.toml");
    if cfg_path.exists() {
        watcher.watch(&cfg_path, RecursiveMode::NonRecursive)?;
    }

    tokio::spawn(async move {
        let _keep_watcher = watcher;
        while fs_rx.recv().await.is_some() {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            while fs_rx.try_recv().is_ok() {}
            match build_site(&watch_root, &watch_site, true) {
                Ok(_) => {
                    let _ = watch_tx.send(());
                }
                Err(e) => error!(error = %e, "rebuild failed"),
            }
        }
    });

    let output_dir = root.join(&site.output_dir);
    let app = build_dev_router(&output_dir, reload_tx);
    let addr = format!("{host}:{port}");
    let listener = TcpListener::bind(&addr).await?;
    info!(url = %format!("http://{addr}"), "live-reload dev server running");

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
