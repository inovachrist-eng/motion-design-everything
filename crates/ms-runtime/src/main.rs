#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bureau;
mod diary;
#[cfg(windows)]
mod tray;

use bureau::{Bureau, Ordre};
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
    open_window: bool,
}

const USAGE: &str =
    "MotionStudio [--port N] [--data-dir DOSSIER] [--workspace DOSSIER] [--headless] [--open]
  --data-dir   données à part : rien n'est écrit dans celles de la personne
  --headless   sans fenêtre ni icône, pour un serveur
  --open       ouvre la fenêtre, même si les réglages disent de rester discret";

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut port = DEFAULT_PORT;
    let mut data_dir = None;
    let mut workspace = None;
    let mut headless = false;
    let mut open_window = false;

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
            "--open" => open_window = true,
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
        open_window,
    }
}

/// The window cannot be drawn: it is said on screen, with what can be done. The program goes on serving the AIs.
fn dis_sans_fenetre(cause: &str) {
    let dit = ms_core::dis!(
        "La fenêtre de Motion Studio n’a pas pu s’ouvrir ({cause}).\n\nMets à jour le pilote de ta carte graphique, puis relance. En attendant, tes vidéos en cours continuent, et une IA reliée peut encore travailler.",
        "The window of Motion Studio could not open ({cause}).\n\nUpdate the driver of your graphics card, then start again. Meanwhile your videos go on, and a linked AI can still work."
    );
    dis_a_lecran(&dit);
}
fn dis_a_lecran(mots: &str) {
    eprintln!("{mots}");
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING};
        let large = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (mots, titre) = (large(mots), large("Motion Studio"));
        // SAFETY: both texts end with a zero and live until the call comes back.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                mots.as_ptr(),
                titre.as_ptr(),
                MB_ICONWARNING,
            );
        }
    }
}

/// Says one thing to the program that holds the port. What it answers, when it answers.
async fn say(bind_addr: &str, what: &str) -> Option<String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let ask = async {
        let mut s = tokio::net::TcpStream::connect(bind_addr).await?;
        let request = format!(
            "{what} HTTP/1.1\r\nHost: {bind_addr}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        s.write_all(request.as_bytes()).await?;
        let mut text = String::new();
        s.read_to_string(&mut text).await?;
        std::io::Result::Ok(text)
    };
    tokio::time::timeout(std::time::Duration::from_secs(3), ask)
        .await
        .ok()?
        .ok()
}
/// True when the program that holds the port is this one, already running.
async fn already_running(bind_addr: &str) -> bool {
    let said = say(bind_addr, "GET /api/health").await;
    said.is_some_and(|t| t.contains(&format!("\"app\":\"{APP_NAME}\"")))
}

async fn run_server(
    cli: &CliArgs,
    places: Places,
    desk: Option<Bureau>,
    shutdown_rx: watch::Receiver<bool>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let end = serve(cli, places, desk, shutdown_rx).await;
    if let Err(e) = &end {
        error!("the program stops: {e}");
    }
    diary::close();
    end
}

async fn serve(
    cli: &CliArgs,
    places: Places,
    desk: Option<Bureau>,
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
                #[cfg(windows)]
                tray::laisse_passer();
                let shown = say(&bind_addr, "POST /api/window").await;
                if !shown.is_some_and(|t| t.contains("\"shown\":true")) {
                    dis_a_lecran(ms_core::langue::l(
                        "Motion Studio tourne déjà, sans sa fenêtre. Quitte-le depuis son icône près de l’horloge, puis relance-le.",
                        "Motion Studio is already running, without its window. Quit it from its icon near the clock, then start it again.",
                    ));
                }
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

    let preferences = queue.preferences().await;
    if let Ok(p) = &preferences {
        ms_core::langue::parle_anglais(p.language == "en");
    }
    let open_wanted = cli.open_window || preferences.is_ok_and(|p| p.open_portal);
    let metrics = Arc::new(MetricsCollector::new());
    diary::follow(queue.watch(), metrics.clone());
    let state = AppState {
        db,
        metrics: metrics.clone(),
        logs_dir: data_dir.join("logs"),
        render_manager: Arc::new(RenderManager::new(data_dir)),
        started_at: Instant::now(),
        bind_addr: bind_addr.clone(),
        atelier: atelier.clone(),
        queue: queue.clone(),
        window: desk.clone().map(|d| {
            let open: ms_api::OpenWindow = Arc::new(move || d.donne(Ordre::Ouvre));
            open
        }),
    };

    let app = build_router(state);
    info!("{APP_NAME} listening on {url}");
    step("listening", "à l'écoute");

    if let Some(d) = desk {
        let moteur = Box::new(ms_app::Moteur {
            queue: queue.clone(),
            atelier,
            rt: tokio::runtime::Handle::current(),
        });
        d.donne(Ordre::Pret {
            moteur,
            ouvre: open_wanted,
        });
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
    if let Some(dossier) = places.tools.as_ref().and_then(|t| t.parent()) {
        match ms_maj::place::marque_tentative_ou_restaure(dossier) {
            Ok(true) => tracing::warn!(
                folder = %dossier.display(),
                "updates: previous version crashed on startup; rolled back to .ancien"
            ),
            Ok(false) => {}
            Err(e) => tracing::warn!(
                error = %e,
                folder = %dossier.display(),
                "updates: startup rollback check failed"
            ),
        }
    }
    places.use_tools();

    if cli.headless {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        rt.block_on(async move {
            let tx = shutdown_tx.clone();
            tokio::spawn(async move {
                let _ = tokio::signal::ctrl_c().await;
                let _ = tx.send(true);
            });
            if let Err(err) = run_server(&cli, places, None, shutdown_rx).await {
                error!("Runtime error: {err}");
                std::process::exit(1);
            }
        });
        return;
    }

    let url = format!("http://{DEFAULT_BIND_HOST}:{}", cli.port);
    let (desk, orders) = Bureau::new();
    let to_desk = desk.clone();
    #[cfg(windows)]
    tray::ecoute_la_fin(desk.clone());
    let stop = shutdown_tx.clone();
    let server = std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        let end = rt.block_on(async move {
            let d = to_desk.clone();
            tokio::spawn(async move {
                if tokio::signal::ctrl_c().await.is_ok() {
                    d.donne(Ordre::Quitte);
                }
            });
            run_server(&cli, places, Some(to_desk), shutdown_rx).await
        });
        if let Err(err) = &end {
            error!("Runtime error: {err}");
            #[cfg(windows)]
            tray::say_error(&err.to_string());
        }
        // Nothing is served any more: neither the icon nor the window must stay behind.
        std::process::exit(end.is_err().into());
    });
    #[cfg(windows)]
    tray::mene(&desk, &orders, &url);
    #[cfg(not(windows))]
    bureau::mene(&desk, &orders, &url);
    let _ = stop.send(true);
    let _ = server.join();
}
