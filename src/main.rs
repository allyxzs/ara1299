use ara1299::catalogo::CATALOG;
use ara1299::grafico::chart_svg;
use ara1299::nucleo::{json_string, result_json, search, themes};
use ara1299::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(query: &str, theme: &str, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1299 — Central Suprema Trabalho (demo, 2026-12-17)",
        "es" => "ARA 1299 — Central Suprema Trabajo (demo, 2026-12-17)",
        _ => "ARA 1299 — Supreme Work Hub (demo, 2026-12-17)",
    };
    println!("{}", title);
    let hits = search(query, theme);
    for e in &hits {
        println!("- ara{} {:<38} [{}] {}", e.n, e.name, e.theme, e.url());
    }
    let th = themes();
    println!("{} agents · {} themes · showing {} (query {:?}, theme {:?})",
        CATALOG.len(), th.len(), hits.len(), query, theme);
    for (t, c) in &th { println!("  {:<28} {}", t, c); }
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}
fn param(req: &str, key: &str) -> String {
    let first = req.lines().next().unwrap_or("");
    let path = first.split_whitespace().nth(1).unwrap_or("");
    if let Some(qs) = path.split('?').nth(1) {
        for pair in qs.split('&') {
            let mut it = pair.splitn(2, '=');
            if it.next() == Some(key) { return url_decode(it.next().unwrap_or("")); }
        }
    }
    String::new()
}
fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes(); let mut out: Vec<u8> = Vec::new(); let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < bytes.len() => {
                let h = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                out.push(u8::from_str_radix(h, 16).unwrap_or(b'%')); i += 3;
            }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12990").expect("bind 127.0.0.1:12990");
    println!("ARA 1299 Supreme Work Hub at http://127.0.0.1:12990");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok())).unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1299\",\"porta\":12990}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &result_json("", ""));
        } else if first.starts_with("GET /api/catalog") {
            respond(&mut stream, "200 OK", "application/json",
                &result_json(&param(&req, "q"), &param(&req, "theme")));
        } else if first.starts_with("POST /api/search") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            if body.trim().starts_with('{') {
                respond(&mut stream, "200 OK", "application/json",
                    &result_json(&json_string(body, "query"), &json_string(body, "theme")));
            } else {
                respond(&mut stream, "400 Bad Request", "application/json", "{\"error\":\"invalid JSON\"}");
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1299 1.0.0"),
        "demo" => show("", "", lang),
        "catalog" | "buscar" => {
            let q = args.get(1).filter(|a| !a.starts_with("--")).map(|s| s.as_str()).unwrap_or("");
            show(q, "", lang);
        }
        "search" => {
            let path = args.get(1).expect("usage: ara1299 search exemplo/busca.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            show(&json_string(&raw, "query"), &json_string(&raw, "theme"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | catalog [term] | search <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
