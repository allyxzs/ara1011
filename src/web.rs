//! Local HTTP server (std only): page + JSON API on 127.0.0.1:10110.
use crate::core::{demo_conditions, guide, Guidance};
use crate::json::{escape, parse_conditions};
use crate::pagina::PAGINA_HTML;
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORTA: u16 = 10110;

pub fn guidance_json(g: &Guidance) -> String {
    let reasons: Vec<String> = g.reasons.iter().map(|r| format!("\"{}\"", escape(r))).collect();
    let checklist: Vec<String> = g.checklist.iter().map(|r| format!("\"{}\"", escape(r))).collect();
    format!(
        "{{\"activity\":\"{}\",\"score\":{:.1},\"verdict\":\"{}\",\"reasons\":[{}],\"checklist\":[{}]}}",
        escape(&g.activity), g.score, g.verdict, reasons.join(","), checklist.join(",")
    )
}

/// Route one request; returns (status, content-type, body). Pure and testable.
pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA_HTML.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json",
            format!("{{\"ok\":true,\"agente\":\"ara1011\",\"porta\":{}}}", PORTA),
        ),
        ("GET", "/api/demo") => (200, "application/json", guidance_json(&guide(&demo_conditions()))),
        ("POST", "/api/guide") | ("POST", "/api/orientar") => match parse_conditions(body) {
            Some(c) if crate::core::ACTIVITIES.contains(&c.activity.as_str()) => {
                (200, "application/json", guidance_json(&guide(&c)))
            }
            _ => (400, "application/json", "{\"error\":\"expected conditions JSON with a valid activity\"}".into()),
        },
        _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))?;
    println!("ARA 1011 Ocean Guide at http://127.0.0.1:{} (local only)", PORTA);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 16384];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut line = head.split_whitespace();
        let method = line.next().unwrap_or("GET");
        let path = line.next().unwrap_or("/");
        let (status, ctype, resp) = handle(method, path, body);
        let status_text = match status {
            200 => "200 OK",
            400 => "400 Bad Request",
            _ => "404 Not Found",
        };
        let _ = write!(
            stream,
            "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status_text,
            ctype,
            resp.len(),
            resp
        );
    }
    Ok(())
}
