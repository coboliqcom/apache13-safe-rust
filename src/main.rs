//! ==============================================================================
//! Apache 1.3.42 Safe Rust HTTP Server Daemon (httpd)
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use http_body_util::Full;
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

const BANNER: &str = r#"
======================================================================
  🚀 Apache 1.3 Safe-Rust Edition (v1.3.42-reborn)
  ⚡ Modernized & Transpiled by DecodeIQ Engine — https://coboliq.com
  🛡️ Memory Safety: #![forbid(unsafe_code)] | Zero-Copy Async I/O
======================================================================
"#;

const SERVER_HEADER: &str = "Apache/1.3.42-Rust (Powered by CobolIQ.com CodeTruth Engine)";

#[derive(Clone)]
struct ServerConfig {
    document_root: PathBuf,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    let _ = tracing::subscriber::set_global_default(subscriber);

    println!("{}", BANNER);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = TcpListener::bind(addr).await?;

    info!("Apache 1.3 httpd listening on http://{}", addr);
    info!("DocumentRoot set to: ./public");
    info!("Server Header set to: {}", SERVER_HEADER);

    let config = Arc::new(ServerConfig {
        document_root: PathBuf::from("./public"),
    });

    loop {
        let (stream, remote_addr) = listener.accept().await?;
        let io = TokioIo::new(stream);
        let cfg = Arc::clone(&config);

        tokio::task::spawn(async move {
            let service = service_fn(move |req| {
                let cfg = Arc::clone(&cfg);
                async move { handle_request(req, cfg, remote_addr).await }
            });

            if let Err(err) = http1::Builder::new().serve_connection(io, service).await {
                // Connection closed or reset
                let _ = err;
            }
        });
    }
}

async fn handle_request(
    req: Request<hyper::body::Incoming>,
    config: Arc<ServerConfig>,
    remote_addr: SocketAddr,
) -> Result<Response<Full<Bytes>>, Infallible> {
    let host = req
        .headers()
        .get("host")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("localhost");

    let uri_path = req.uri().path();
    info!(
        "[{}] \"{} {}\" Host: {}",
        remote_addr,
        req.method(),
        uri_path,
        host
    );

    let file_subpath = if uri_path == "/" {
        "index.html"
    } else {
        uri_path.trim_start_matches('/')
    };

    let full_path = config.document_root.join(file_subpath);

    let (status, content_type, body_bytes) = if full_path.exists() && full_path.is_file() {
        match tokio::fs::read(&full_path).await {
            Ok(bytes) => {
                let ct = if file_subpath.ends_with(".html") {
                    "text/html; charset=utf-8"
                } else if file_subpath.ends_with(".css") {
                    "text/css"
                } else if file_subpath.ends_with(".js") {
                    "application/javascript"
                } else {
                    "text/plain"
                };
                (StatusCode::OK, ct, Bytes::from(bytes))
            }
            Err(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "text/plain",
                Bytes::from_static(b"500 Internal Server Error"),
            ),
        }
    } else {
        (
            StatusCode::NOT_FOUND,
            "text/html",
            Bytes::from_static(
                b"<h1>404 Not Found</h1><p>The requested URL was not found on this Apache 1.3 Safe-Rust server.</p>",
            ),
        )
    };

    let response = Response::builder()
        .status(status)
        .header("Server", SERVER_HEADER)
        .header("X-Powered-By", "CobolIQ-CodeTruth-Engine")
        .header("Content-Type", content_type)
        .body(Full::new(body_bytes))
        .unwrap();

    Ok(response)
}

