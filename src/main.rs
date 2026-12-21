//! GlicoConta — Servidor HTTP/PWA em Rust puro (zero dependências externas)
//! Compartilha toda a lógica de negócio (`src/api.rs`) com o app Android Tauri v2 (`src-tauri/`).

mod api;
mod calc;
mod foods;
mod json;
mod models;
mod store;
mod web;

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use store::{AppData, Store};

fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .or_else(|| std::env::var("PORT").ok().and_then(|s| s.parse().ok()))
        .unwrap_or(8080);

    let bind_addr = format!("0.0.0.0:{}", port);
    let listener = match TcpListener::bind(&bind_addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Erro ao iniciar servidor em {}: {}", bind_addr, e);
            std::process::exit(1);
        }
    };

    let store = Store::new("data/glicoconta.json");
    let initial_data = store.load();
    let state = Arc::new(Mutex::new((store, initial_data)));

    println!("====================================================");
    println!("  GlicoConta — Contagem de Carboidratos DM1 (Rust)  ");
    println!("  Manual SBD 2023 | Esquema NPH + Regular           ");
    println!("====================================================");
    println!("  Computador: http://localhost:{}", port);
    println!("  Celular (mesma rede Wi-Fi): http://<SEU-IP>:{}", port);
    println!("  Dados salvos em: data/glicoconta.json");
    println!("  Pressione Ctrl+C para encerrar.");
    println!("====================================================");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state_ref = Arc::clone(&state);
                thread::spawn(move || {
                    let _ = handle_client(stream, state_ref);
                });
            }
            Err(e) => eprintln!("Erro de conexão: {}", e),
        }
    }
}

fn handle_client(mut stream: TcpStream, state: Arc<Mutex<(Store, AppData)>>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;

    let mut buffer = Vec::new();
    let mut temp = [0u8; 4096];
    let header_end;

    loop {
        let n = stream.read(&mut temp)?;
        if n == 0 {
            return Ok(());
        }
        buffer.extend_from_slice(&temp[..n]);
        if let Some(pos) = find_header_end(&buffer) {
            header_end = Some(pos);
            break;
        }
        if buffer.len() > 65536 {
            return write_response(&mut stream, "413 Payload Too Large", "text/plain", b"too large", None);
        }
    }

    let h_end = match header_end {
        Some(p) => p,
        None => return Ok(()),
    };

    let header_str = String::from_utf8_lossy(&buffer[..h_end]).to_string();
    let mut lines = header_str.lines();
    let request_line = match lines.next() {
        Some(l) => l,
        None => return Ok(()),
    };

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");

    let mut content_length: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().unwrap_or(0);
            }
        }
    }

    let body_start = h_end + 4;
    while buffer.len() < body_start + content_length {
        let n = stream.read(&mut temp)?;
        if n == 0 {
            break;
        }
        buffer.extend_from_slice(&temp[..n]);
    }
    let body = if buffer.len() >= body_start {
        let end = (body_start + content_length).min(buffer.len());
        String::from_utf8_lossy(&buffer[body_start..end]).to_string()
    } else {
        String::new()
    };

    let (path, query) = match raw_path.split_once('?') {
        Some((p, q)) => (p, q),
        None => (raw_path, ""),
    };

    if method == "OPTIONS" {
        return write_cors_ok(&mut stream);
    }

    if method == "GET" {
        match path {
            "/" | "/index.html" => {
                return write_response(&mut stream, "200 OK", "text/html; charset=utf-8", web::INDEX_HTML.as_bytes(), None);
            }
            "/style.css" => {
                return write_response(&mut stream, "200 OK", "text/css; charset=utf-8", web::STYLE_CSS.as_bytes(), None);
            }
            "/app.js" => {
                return write_response(&mut stream, "200 OK", "application/javascript; charset=utf-8", web::APP_JS.as_bytes(), None);
            }
            "/manifest.json" => {
                return write_response(&mut stream, "200 OK", "application/manifest+json; charset=utf-8", web::MANIFEST_JSON.as_bytes(), None);
            }
            "/sw.js" => {
                return write_response(&mut stream, "200 OK", "application/javascript; charset=utf-8", web::SW_JS.as_bytes(), None);
            }
            "/icon.svg" => {
                return write_response(&mut stream, "200 OK", "image/svg+xml", web::ICON_SVG.as_bytes(), None);
            }
            _ => {}
        }
    }

    let api_resp = {
        let mut guard = state.lock().unwrap();
        let (store, data) = &mut *guard;
        api::handle_api(method, path, query, &body, store, data)
    };

    match api_resp {
        Some(r) => {
            let status = format!("{} {}", r.status, r.status_text);
            write_response(&mut stream, &status, r.content_type, r.body.as_bytes(), r.download_name)
        }
        None => write_response(
            &mut stream,
            "404 Not Found",
            "application/json; charset=utf-8",
            br#"{"error":"Rota nao encontrada"}"#,
            None,
        ),
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn write_cors_ok(stream: &mut TcpStream) -> std::io::Result<()> {
    let resp = "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n";
    stream.write_all(resp.as_bytes())
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
    download_name: Option<&str>,
) -> std::io::Result<()> {
    let disp = match download_name {
        Some(name) => format!("Content-Disposition: attachment; filename=\"{}\"\r\n", name),
        None => String::new(),
    };
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\n{}Content-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        disp,
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)
}
