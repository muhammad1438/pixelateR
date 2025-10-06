use clap::Parser;
use mime_guess::from_path;
use percent_encoding::percent_decode_str;
use std::{
    fs,
    io::Read,
    net::ToSocketAddrs,
    path::{Path, PathBuf},
};
use tiny_http::{Response, Server, StatusCode};

#[derive(Parser, Debug)]
#[command(name = "pixelater-web-serve", about = "Static server for PixelateR Web GUI")]
struct Args {
    /// Root directory to serve (defaults to ../web relative to this binary)
    #[arg(long)]
    root: Option<PathBuf>,

    /// Port to listen on
    #[arg(long, default_value_t = 8080)]
    port: u16,

    /// Bind address
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap());
    let default_root = exe_dir.join("../web");
    let root = args.root.unwrap_or(default_root);
    let root = fs::canonicalize(&root)
        .map_err(|e| anyhow::anyhow!("failed to resolve root {}: {}", root.display(), e))?;

    let addr = format!("{}:{}", args.host, args.port);
    // Ensure address is valid
    let _ = addr
        .to_socket_addrs()
        .map_err(|e| anyhow::anyhow!("invalid bind address {}: {}", addr, e))?;

    println!("Serving {} on http://{}", root.display(), addr);
    let server = Server::http(&addr).map_err(|e| anyhow::anyhow!("failed to bind: {}", e))?;

    for request in server.incoming_requests() {
        let url = request.url();
        // Drop query string
        let path_str = url.split('?').next().unwrap_or("/");
        let decoded = percent_decode_str(path_str).decode_utf8_lossy();

        let mut rel = decoded.trim_start_matches('/');
        if rel.is_empty() {
            rel = "index.html";
        }

        // Prevent path traversal
        let candidate = root.join(rel);
        let resolved = fs::canonicalize(&candidate).unwrap_or(candidate.clone());
        let is_inside = resolved.starts_with(&root);

        let mut chosen: Option<PathBuf> = None;
        if is_inside && resolved.is_file() {
            chosen = Some(resolved);
        } else if is_inside && resolved.is_dir() {
            let index = resolved.join("index.html");
            if index.is_file() { chosen = Some(index); }
        } else if is_inside {
            // Try appending .html
            let html_try = candidate.with_extension("html");
            if html_try.is_file() { chosen = Some(html_try); }
        }

        let response = if let Some(file_path) = chosen {
            match fs::File::open(&file_path) {
                Ok(mut f) => {
                    let mut buf = Vec::new();
                    if let Err(e) = f.read_to_end(&mut buf) {
                        Response::from_string(format!("I/O error: {}", e))
                            .with_status_code(StatusCode(500))
                    } else {
                        let mime = from_path(&file_path).first_or_octet_stream();
                        let mut resp = Response::from_data(buf);
                        let _ = resp.add_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], mime.as_ref()).unwrap());
                        // Enable COOP/COEP for SharedArrayBuffer
                        let _ = resp.add_header(tiny_http::Header::from_bytes(&b"Cross-Origin-Opener-Policy"[..], &b"same-origin"[..]).unwrap());
                        let _ = resp.add_header(tiny_http::Header::from_bytes(&b"Cross-Origin-Embedder-Policy"[..], &b"require-corp"[..]).unwrap());
                        // CORS allow same-origin fetches
                        let _ = resp.add_header(tiny_http::Header::from_bytes(&b"Access-Control-Allow-Origin"[..], &b"*"[..]).unwrap());
                        resp
                    }
                }
                Err(e) => Response::from_string(format!("Not Found: {}", e))
                    .with_status_code(StatusCode(404)),
            }
        } else {
            let mut resp = Response::from_string("Not Found").with_status_code(StatusCode(404));
            let _ = resp.add_header(tiny_http::Header::from_bytes(&b"Cross-Origin-Opener-Policy"[..], &b"same-origin"[..]).unwrap());
            let _ = resp.add_header(tiny_http::Header::from_bytes(&b"Cross-Origin-Embedder-Policy"[..], &b"require-corp"[..]).unwrap());
            resp
        };

        let _ = request.respond(response);
    }

    Ok(())
}
