use ara1463::grafico::chart_svg;
use ara1463::json::{escape, parse_satellites};
use ara1463::nucleo::{demo_satellites, solution_json, solve, Solution};
use ara1463::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Solution, lang: &str) {
    let (title, pos, bias, sat, res) = match lang {
        "pt" => ("ARA 1463 — Laboratório de GPS e Navegação (demo, 2026-12-18)",
                 "receptor", "viés de relógio", "satélite", "resíduo"),
        "es" => ("ARA 1463 — Laboratorio de GPS y Navegación (demo, 2026-12-18)",
                 "receptor", "sesgo de reloj", "satélite", "residuo"),
        _ => ("ARA 1463 — GPS and Navigation Lab (demo, 2026-12-18)",
              "receiver", "clock bias", "satellite", "residual"),
    };
    println!("{}", title);
    println!("{} x={:.2} m  y={:.2} m  {}={:.2} m  RMS={:.3} m  GDOP={:.2}  ({} iterations)",
        pos, s.x, s.y, bias, s.clock_bias, s.rms, s.gdop, s.iterations);
    for a in &s.satellites {
        println!("- {} {:<6} pseudorange {:>8.2} m  {} {:+.3} m",
            sat, a.name, a.pseudorange, res, a.residual);
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14630").expect("bind 127.0.0.1:14630");
    println!("ARA 1463 GPS and Navigation Lab at http://127.0.0.1:14630");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1463\",\"porta\":14630}");
        } else if first.starts_with("GET /api/demo") {
            let s = solve(&demo_satellites()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &solution_json(&s));
        } else if first.starts_with("POST /api/solve") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_satellites(body).and_then(|sats| solve(&sats)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &solution_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en";
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() {
            lang = match raw[i + 1].as_str() { "pt" => "pt", "es" => "es", _ => "en" };
            i += 2;
        } else {
            args.push(raw[i].clone());
            i += 1;
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1463 1.0.0"),
        "demo" => show(&solve(&demo_satellites()).unwrap(), lang),
        "solve" => {
            let path = args.get(1).expect("usage: ara1463 solve exemplo/satelites.json");
            let text = std::fs::read_to_string(path).expect("read example");
            let sats = parse_satellites(&text).expect("parse satellites");
            match solve(&sats) {
                Ok(s) => show(&s, lang),
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_satellites())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | solve <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
