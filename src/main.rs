use ara1083::grafico::demo_chart;
use ara1083::json::parse_buildings;
use ara1083::nucleo::{assess, demo_buildings, summary_json, Summary};
use ara1083::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1083 — Guardião de Prédios (demo, 2026-12-17)",
        "es" => "ARA 1083 — Guardián de Edificios (demo, 2026-12-17)",
        _ => "ARA 1083 — Building Guardian (demo, 2026-12-17)",
    };
    println!("{}", title);
    for a in &s.ranking {
        println!("- {:<14} overall {:>5.2} {:<8} fire {:.1} electrical {:.1} structural {:.1} hydraulic {:.1} -> {}",
            a.name, a.overall, a.level, a.fire, a.electrical, a.structural, a.hydraulic, a.actions.join(", "));
    }
    println!("{} buildings · mean overall {:.2} · {} high/critical · worst {}", s.count, s.mean_overall, s.high, s.worst);
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:10830").expect("bind 127.0.0.1:10830");
    println!("ARA 1083 Building Guardian at http://127.0.0.1:10830");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let m = stream.read(&mut buf).unwrap_or(0);
            if m == 0 { break; }
            raw.extend_from_slice(&buf[..m]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1083\",\"porta\":10830}");
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_buildings()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/assess") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_buildings(body).and_then(|b| assess(&b)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json", &format!("{{\"error\":\"{}\"}}", e)),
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
        "--version" | "version" => println!("ara1083 1.0.0"),
        "demo" => show(&assess(&demo_buildings()).unwrap(), lang),
        "assess" | "avaliar" => {
            let path = args.get(1).expect("usage: ara1083 assess exemplo/predios.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            show(&assess(&parse_buildings(&raw).expect("parse buildings")).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, demo_chart()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | assess <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"); std::process::exit(2); }
    }
}
