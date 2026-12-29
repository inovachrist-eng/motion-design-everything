#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod diary;
mod tray;

use ms_api::{build_router, AppState};
use ms_core::{APP_NAME, DEFAULT_BIND_HOST, DEFAULT_PORT};
use ms_db::Database;
use ms_films::{Library, Places, RenderQueue};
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
    data_dir: Option<PathBuf>,
    workspace: Option<PathBuf>,
    headless: bool,
    open_browser: bool,
}

const USAGE: &str =
    "MotionStudio [--port N] [--data-dir DOSSIER] [--workspace DOSSIER] [--headless] [--open]
  --data-dir   données à part : rien n'est écrit dans celles de la personne";

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut port = DEFAULT_PORT;
    let mut data_dir = None;
    let mut workspace = None;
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
                    data_dir = std::path::absolute(val).ok();
                }
            }
            "--workspace" => {
                if let Some(val) = args.next() {
                    workspace = std::path::absolute(val).ok();
                }
            }
            "--headless" => headless = true,
            "--open" => open_browser = true,
            // Never start on a word that was not understood: it would open the person's real data.
            other => {
                let asked = matches!(other, "--help" | "-h");
                if !asked {
                    eprintln!("Option inconnue : {other}");
                }
                println!("{USAGE}");
                std::process::exit(if asked { 0 } else { 2 });
            }
        }
    }

    CliArgs {
        port,
        data_dir,
        workspace,
        headless,
        open_browser,
    }
}

fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(url).spawn();
    #[cfg(not(target_os = "windows"))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

/// True when the program that holds the port is this one, already running.
async fn already_running(bind_addr: &str) -> bool {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let ask = async {
        let mut s = tokio::net::TcpStream::connect(bind_addr).await?;
        let request =
            format!("GET /api/health HTTP/1.1\r\nHost: {bind_addr}\r\nConnection: close\r\n\r\n");
        s.write_all(request.as_bytes()).await?;
        let mut text = String::new();
        s.read_to_string(&mut text).await?;
        std::io::Result::Ok(text.contains(&format!("\"app\":\"{APP_NAME}\"")))
    };
    matches!(
        tokio::time::timeout(std::time::Duration::from_secs(3), ask).await,
        Ok(Ok(true))
    )
}

async fn run_server(
    cli: &CliArgs,
    places: Places,
    shutdown_rx: watch::Receiver<bool>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let end = serve(cli, places, shutdown_rx).await;
    if let Err(e) = &end {
        error!("the program stops: {e}");
    }
    diary::close();
    end
}

async fn serve(
    cli: &CliArgs,
    places: Places,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let bind_addr = format!("{DEFAULT_BIND_HOST}:{}", cli.port);
    let url = format!("http://{bind_addr}");
    // A slow start says which step took the time, in the journal of the program.
    let start = Instant::now();
    let step = |what: &str, said: &str| {
        let ms = start.elapsed().as_millis() as u64;
        info!(ms, "start: {what}");
        diary::note("départ", &format!("{said} à {ms} ms"));
    };
    // The port first: a second copy must not touch the database of the first.
    let listener = match TcpListener::bind(&bind_addr).await {
        Ok(l) => l,
        Err(_) if already_running(&bind_addr).await => {
            info!("{APP_NAME} is already running on {url}");
            if !cli.headless {
                open_browser(&url);
            }
            return Ok(());
        }
        Err(e) => {
            return Err(format!(
                "Le port {} est pris par un autre programme ({e}). Relance avec : MotionStudio --port {}",
                cli.port,
                cli.port.wrapping_add(10)
            )
            .into());
        }
    };
    let data_dir = places.data.clone();
    diary::open(&data_dir, &places.version());
    info!(data = %data_dir.display(), engine = %places.engine.display(), "folders");
    // The voice tools are asked by path from the engine folder.
    if places.engine.is_dir() {
        std::env::set_current_dir(&places.engine)?;
    }
    if let Err(e) = places.remember_place() {
        tracing::warn!(error = %e, "The folder of the program could not be remembered");
    }
    step("port and folders ready", "port et dossiers prêts");
    let db = Database::connect(&data_dir.join("motion-studio.db")).await?;
    step("database open", "base ouverte");
    // The downloaded program draws at once: its browser comes while the person looks around.
    if places.tools.is_some() && places.browser().is_none() {
        let places = places.clone();
        tokio::spawn(async move {
            if let Err(e) = places.fetch_browser().await {
                error!("browser: {e}");
            }
        });
    }
    let queue = RenderQueue::open(db.clone(), Library::new(Arc::new(places))).await?;
    step("films and queue read", "projets et file lus");

    let atelier = ms_films::Atelier::new(
        queue.library().places().atelier.clone(),
        queue.library().clone(),
    );
    match atelier.part_from_library() {
        Ok(0) => {}
        Ok(n) => info!("{n} items of the library left the memory of the person"),
        Err(e) => tracing::warn!(error = %e, "The library is still mixed with the memory"),
    }
    step("atelier ready", "atelier prêt");

    let open_wanted = queue.preferences().await.is_ok_and(|p| p.open_portal);
    let metrics = Arc::new(MetricsCollector::new());
    diary::follow(queue.watch(), metrics.clone());
    let state = AppState {
        db,
        metrics: metrics.clone(),
        render_manager: Arc::new(RenderManager::new(data_dir)),
        started_at: Instant::now(),
        bind_addr: bind_addr.clone(),
        atelier,
        queue: queue.clone(),
    };

    let app = build_router(state);
    info!("{APP_NAME} listening on {url}");
    step("listening", "à l'écoute");

    let asked = open_wanted && !cli.headless;
    if cli.open_browser || asked {
        open_browser(&url);
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = shutdown_rx.changed().await;
            info!("Shutting down {APP_NAME} cleanly...");
            queue.close().await;
        })
        .await?;

    Ok(())
}

fn main() {
    use tracing_subscriber::prelude::*;
    let words = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_filter(words))
        .with(diary::Faults)
        .init();

    std::panic::set_hook(Box::new(|info| {
        diary::fell(info.location());
        error!("Unhandled panic in {APP_NAME}: {info}");
    }));

    let cli = parse_args();
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let exe = std::env::current_exe().unwrap_or_default();
    let places = Places::find(&exe, cli.data_dir.clone(), cli.workspace.clone());
    places.use_tools();

    if cli.headless {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let tx = shutdown_tx.clone();
            tokio::spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                let _ = tx.send(true);
            });
            if let Err(err) = run_server(&cli, places, shutdown_rx).await {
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
                if let Err(err) = run_server(&cli, places, shutdown_rx).await {
                    error!("Runtime error: {err}");
                    tray::say_error(&err.to_string());
                }
            });
            // Nothing is served any more: the icon must not stay behind.
            std::process::exit(0);
        });

        tray::run_tray(url, shutdown_tx);
        let _ = server_handle.join();
    }

    #[cfg(not(target_os = "windows"))]
    {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let tx = shutdown_tx.clone();
            tokio::spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                let _ = tx.send(true);
            });
            if let Err(err) = run_server(&cli, places, shutdown_rx).await {
                error!("Runtime error: {err}");
                std::process::exit(1);
            }
        });
    }
}
