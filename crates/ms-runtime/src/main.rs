#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod tray;

use ms_api::{build_router, AppState};
use ms_core::{APP_NAME, DEFAULT_BIND_HOST, DEFAULT_PORT};
use ms_db::Database;
use ms_metrics::MetricsCollector;
use ms_worker_host::RenderManager;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tracing::{error, info};

struct CliArgs {
    port: u16,
    data_dir: PathBuf,
    headless: bool,
    open_browser: bool,
}

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut port = DEFAULT_PORT;
    let mut data_dir = PathBuf::from("data");
    let mut headless = false;
    let mut open_browser = false;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => {
                if let Some(val) = args.next() {
                    if let Ok(p) = val.parse::<u16>() {
                        port = p;
                    }
                }
            }
            "--data-dir" => {
                if let Some(val) = args.next() {
                    data_dir = PathBuf::from(val);
                }
            }
            "--headless" => headless = true,
            "--open" => open_browser = true,
            _ => {}
        }
    }

    CliArgs {
        port,
        data_dir,
        headless,
        open_browser,
    }
}

fn resolve_dashboard_dist() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("portail/dist"),
        PathBuf::from("apps/dashboard/dist"),
        PathBuf::from("dashboard/dist"),
    ];
    candidates.into_iter().find(|c| c.exists())
}

async fn run_server(
    cli: &CliArgs,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let db_path = cli.data_dir.join("motion-studio.db");
    let db = Database::connect(&db_path).await?;
    let bind_addr = format!("{DEFAULT_BIND_HOST}:{}", cli.port);
    let url = format!("http://{bind_addr}");

    let state = AppState {
        db,
        metrics: Arc::new(MetricsCollector::new()),
        render_manager: Arc::new(RenderManager::new(cli.data_dir.clone())),
        started_at: Instant::now(),
        bind_addr: bind_addr.clone(),
        dashboard_dist: resolve_dashboard_dist(),
    };

    let app = build_router(state);
    let listener = TcpListener::bind(&bind_addr).await?;
    info!("{APP_NAME} listening on {url}");

    if cli.open_browser {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", &url])
                .spawn();
        }
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = shutdown_rx.changed().await;
            info!("Shutting down {APP_NAME} cleanly...");
        })
        .await?;

    Ok(())
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    std::panic::set_hook(Box::new(|info| {
        error!("Unhandled panic in {APP_NAME}: {info}");
    }));

    let cli = parse_args();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    if cli.headless {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let tx = shutdown_tx.clone();
            tokio::spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                let _ = tx.send(true);
            });
            if let Err(err) = run_server(&cli, shutdown_rx).await {
                error!("Runtime error: {err}");
                std::process::exit(1);
            }
        });
        return;
    }

    #[cfg(target_os = "windows")]
    {
        let url = format!("http://{DEFAULT_BIND_HOST}:{}", cli.port);
        let server_handle = std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
            rt.block_on(async move {
                if let Err(err) = run_server(&cli, shutdown_rx).await {
                    error!("Runtime error: {err}");
                }
            });
        });

        tray::run_tray(url, shutdown_tx);
        let _ = server_handle.join();
    }

    #[cfg(not(target_os = "windows"))]
    {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let _ = run_server(&cli, shutdown_rx).await;
        });
    }
}
