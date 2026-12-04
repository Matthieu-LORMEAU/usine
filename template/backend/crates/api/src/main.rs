//! `api` serves HTTP; `api migrate` applies migrations (run once per deploy, as the schema
//! owner); `api healthcheck` is the Docker healthcheck (the image has no shell or curl).

use std::{
    env,
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    process::ExitCode,
    time::Duration,
};

use api::{AppState, google::GoogleConfig};
use tracing_subscriber::EnvFilter;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();
    let result = match env::args().nth(1).as_deref() {
        None | Some("serve") => serve().await,
        Some("migrate") => migrate().await,
        Some("healthcheck") => healthcheck(),
        Some(other) => {
            Err(format!("unknown command {other:?}; use serve, migrate or healthcheck").into())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "fatal");
            ExitCode::FAILURE
        }
    }
}

/// JSON logs in production (`LOG_FORMAT=json`), readable ones in development.
fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    if env::var("LOG_FORMAT").as_deref() == Ok("json") {
        builder.json().init();
    } else {
        builder.init();
    }
}

fn required(name: &str) -> Result<String, BoxError> {
    env::var(name).map_err(|_| format!("{name} is not set").into())
}

async fn serve() -> Result<(), BoxError> {
    let pool = app::connect(&required("DATABASE_URL")?).await?;
    let google = GoogleConfig::from_env()?;
    if google.is_none() {
        tracing::info!(
            "Google sign-in is off (GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET, PUBLIC_URL not set)"
        );
    }
    tokio::spawn(delete_expired_sessions(pool.clone()));

    let addr: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".into())
        .parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!(%addr, "listening");
    axum::serve(listener, api::router(AppState { pool, google }))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn migrate() -> Result<(), BoxError> {
    let pool = app::connect(&required("DATABASE_URL")?).await?;
    app::migrate(&pool).await?;
    tracing::info!("migrations applied");
    Ok(())
}

fn healthcheck() -> Result<(), BoxError> {
    let mut stream =
        TcpStream::connect_timeout(&"127.0.0.1:8080".parse()?, Duration::from_secs(2))?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    stream.write_all(b"GET /api/health HTTP/1.0\r\nHost: localhost\r\n\r\n")?;
    let mut status_line = [0u8; 12]; // "HTTP/1.1 204"
    stream.read_exact(&mut status_line)?;
    if status_line.ends_with(b" 204") {
        Ok(())
    } else {
        Err("unhealthy".into())
    }
}

async fn delete_expired_sessions(pool: app::PgPool) {
    let mut every_hour = tokio::time::interval(Duration::from_secs(3600));
    loop {
        every_hour.tick().await;
        match app::auth::delete_expired_sessions(&pool).await {
            Ok(deleted) => tracing::debug!(deleted, "expired sessions deleted"),
            Err(error) => tracing::warn!(%error, "deleting expired sessions failed"),
        }
    }
}

/// Docker sends SIGTERM on stop and deploy: finish in-flight requests, then exit.
async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::warn!(%error, "can't listen for Ctrl-C");
            std::future::pending::<()>().await;
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "can't listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
    tracing::info!("shutting down");
}
