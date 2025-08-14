use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use std::env;
use tracing::info;

#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().body("ok")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Basic logging setup; override level via RUST_LOG env var
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();

    // HTTP bind address (defaults to 0.0.0.0:8080)
    let http_addr = env::var("HTTP_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());

    // Optionally start WebTransport runner when the feature is enabled.
    // This is a placeholder; it logs configuration and returns immediately.
    #[cfg(feature = "webtransport")]
    {
        let cert = env::var("WT_CERT").ok();
        let key = env::var("WT_KEY").ok();
        let wt_addr = env::var("WT_ADDR").unwrap_or_else(|_| "0.0.0.0:4433".to_string());
        if let (Some(cert), Some(key)) = (cert, key) {
            tokio::spawn(async move {
                if let Err(e) = rustbackendwebtransport::wt::run(&cert, &key, &wt_addr).await {
                    eprintln!("WebTransport runner error: {e}");
                }
            });
        } else {
            info!("WebTransport disabled: set WT_CERT and WT_KEY to enable placeholder runner");
        }
    }

    info!("HTTP server listening on {http_addr}");

    HttpServer::new(|| App::new().service(health))
        .bind(http_addr)?
        .run()
        .await
}

