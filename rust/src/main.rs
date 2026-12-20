#![windows_subsystem = "windows"]

//! Генератор паролей (Rust) — веб-интерфейс на http://localhost:5004
//! Случайность — системный криптографический генератор Windows (BCryptGenRandom).
//! Только стандартная библиотека, внешних зависимостей нет.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{exit, Command};
use std::os::windows::process::CommandExt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const PORT: u16 = 5004;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const AMBIGUOUS: &[u8] = b"l1IoO0";

/// Heartbeat: страница стучится каждые 3 сек; нет стука 15 сек — выходим.
static LAST_HEARTBEAT: AtomicU64 = AtomicU64::new(0);

fn epoch_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

// ---------- криптографический рандом через Windows API ----------
#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(algorithm: usize, buffer: *mut u8, length: u32, flags: u32) -> i32;
}

fn secure_random_byte() -> u8 {
    loop {
        let mut b: u8 = 0;
        // флаг 2 = BCRYPT_USE_SYSTEM_PREFERRED_RNG
        let status = unsafe { BCryptGenRandom(0, &mut b, 1, 2) };
        if status == 0 {
            return b;
        }
    }
}

fn generate(length: usize, digits: bool, symbols: bool, no_ambiguous: bool) -> Option<String> {
    let mut alphabet: Vec<u8> = Vec::new();
    alphabet.extend_from_slice(b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ");
    if digits {
        alphabet.extend_from_slice(b"0123456789");
    }
    if symbols {
        alphabet.extend_from_slice(b"!@#$%^&*()-_=+");
    }
    if no_ambiguous {
        alphabet.retain(|c| !AMBIGUOUS.contains(c));
    }
    if alphabet.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(length);
    for _ in 0..length {
        let idx = secure_random_byte() as usize % alphabet.len();
        out.push(alphabet[idx] as char);
    }
    Some(out)
}

fn strength(length: usize, digits: bool, symbols: bool) -> (&'static str, &'static str) {
    let score = length / 4 + digits as usize + symbols as usize;
    if score <= 2 {
        ("Слабый", "err")
    } else if score <= 4 {
        ("Средний", "warn")
    } else {
        ("Надёжный", "ok")
    }
}

const HTML: &str = r##"<!DOCTYPE html>
<html lang="ru"><head><meta charset="utf-8"><title>Генератор паролей</title>
<style>
  * { margin:0; padding:0; box-sizing:border-box; font-family:'Segoe UI',system-ui,sans-serif; }
  body {
    min-height:100vh; display:flex; align-items:center; justify-content:center;
    background: radial-gradient(1200px 600px at 20% 10%, #1b2a4a 0%, #0d1117 55%);
    color:#e6edf3; padding:24px;
  }
  .card {
    width:100%; max-width:640px; background:rgba(22,27,34,.85);
    border:1px solid #30363d; border-radius:16px; padding:32px;
    box-shadow:0 20px 60px rgba(0,0,0,.5); backdrop-filter:blur(8px);
  }
  h1 { font-size:24px; margin-bottom:4px; color:#79c0ff; }
  .sub { color:#8b949e; font-size:14px; margin-bottom:24px; }
  .result {
    background:#0d1117; border:1px solid #21262d; border-radius:10px;
    padding:18px; font-family:Consolas,monospace; font-size:20px; color:#3fb950;
    word-break:break-all; margin-bottom:8px; min-height:58px;
  }
  .badge { display:inline-block; padding:2px 10px; border-radius:999px; font-size:13px; margin-bottom:20px; }
  .badge.ok { background:rgba(46,160,67,.2); color:#3fb950; }
  .badge.warn { background:rgba(210,153,34,.2); color:#d29922; }
  .badge.err { background:rgba(248,81,73,.2); color:#f85149; }
  .row { margin-bottom:16px; }
  .row label { font-size:13px; color:#8b949e; text-transform:uppercase; letter-spacing:.5px; display:block; margin-bottom:8px; }
  input[type=range] { width:100%; accent-color:#1f6feb; }
  .lenval { color:#79c0ff; font-weight:600; }
  .checks { display:flex; flex-direction:column; gap:8px; margin-bottom:20px; }
  .checks label { font-size:14px; color:#c9d1d9; display:flex; gap:8px; align-items:center; cursor:pointer; }
  .checks input { accent-color:#1f6feb; width:16px; height:16px; }
  .actions { display:flex; gap:12px; }
  button {
    flex:1; padding:14px 18px; border:none; border-radius:10px; font-size:15px;
    font-weight:600; cursor:pointer; transition:.15s; color:#fff;
  }
  .btn-gen { background:linear-gradient(135deg,#1f6feb,#388bfd); }
  .btn-gen:hover { background:linear-gradient(135deg,#388bfd,#58a6ff); }
  .btn-copy { background:#21262d; border:1px solid #30363d; color:#c9d1d9; }
  .btn-copy:hover { background:#30363d; }
</style></head><body>
<div class="card">
  <h1>Генератор паролей (Rust)</h1>
  <div class="sub">Криптостойкие пароли через BCryptGenRandom — всё локально, без зависимостей</div>
  <div class="result" id="pwd">—</div>
  <span class="badge ok" id="strength">—</span>
  <div class="row">
    <label>Длина: <span class="lenval" id="lenval">16</span></label>
    <input type="range" id="len" min="4" max="64" value="16" oninput="gen()">
  </div>
  <div class="checks">
    <label><input type="checkbox" id="digits" checked onchange="gen()"> Цифры (0-9)</label>
    <label><input type="checkbox" id="symbols" checked onchange="gen()"> Символы (!@#$%^&*...)</label>
    <label><input type="checkbox" id="noamb" checked onchange="gen()"> Без похожих символов (l, 1, I, O, 0)</label>
  </div>
  <div class="actions">
    <button class="btn-gen" onclick="gen()">Сгенерировать</button>
    <button class="btn-copy" onclick="copyPwd()">Копировать</button>
  </div>
</div>
<script>
async function gen(){
  const p=new URLSearchParams({
    len:document.getElementById('len').value,
    digits:document.getElementById('digits').checked,
    symbols:document.getElementById('symbols').checked,
    noamb:document.getElementById('noamb').checked});
  document.getElementById('lenval').textContent=document.getElementById('len').value;
  const r=await(await fetch('/api/gen?'+p)).json();
  document.getElementById('pwd').textContent=r.password||'—';
  const b=document.getElementById('strength');
  b.textContent=r.label;b.className='badge '+r.cls;
}
async function copyPwd(){
  const t=document.getElementById('pwd').textContent;
  if(t&&t!=='—'){await navigator.clipboard.writeText(t);
    const b=document.getElementById('strength');b.textContent=b.textContent.replace(' ✓ скопировано','')+' ✓ скопировано';}
}
gen();
setInterval(()=>fetch('/api/heartbeat'),3000);
</script></body></html>"##;

// ---------- HTTP ----------

fn send(stream: &mut std::net::TcpStream, body: &str, ctype: &str) {
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        ctype, body.len(), body
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn query_param<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let q = path.split('?').nth(1)?;
    for pair in q.split('&') {
        let mut kv = pair.splitn(2, '=');
        if kv.next() == Some(key) {
            return kv.next();
        }
    }
    None
}

fn handle(mut stream: std::net::TcpStream) {
    let mut buf = [0u8; 8192];
    let n = match stream.read(&mut buf) { Ok(n) if n > 0 => n, _ => return };
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let first = req.lines().next().unwrap_or("").to_string();
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("").to_string();

    if method != "GET" {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        return;
    }

    if path == "/" {
        LAST_HEARTBEAT.store(epoch_secs(), Ordering::Relaxed);
        send(&mut stream, HTML, "text/html");
    } else if path.starts_with("/api/gen") {
        let len: usize = query_param(&path, "len").and_then(|v| v.parse().ok()).unwrap_or(16).clamp(4, 64);
        let digits = query_param(&path, "digits") == Some("true");
        let symbols = query_param(&path, "symbols") == Some("true");
        let noamb = query_param(&path, "noamb") == Some("true");
        let (label, cls) = strength(len, digits, symbols);
        let body = match generate(len, digits, symbols, noamb) {
            Some(pwd) => format!("{{\"password\":\"{}\",\"label\":\"Надёжность: {}\",\"cls\":\"{}\"}}", pwd, label, cls),
            None => "{\"password\":\"\",\"label\":\"Включите хотя бы один набор\",\"cls\":\"err\"}".to_string(),
        };
        send(&mut stream, &body, "application/json");
    } else if path == "/api/heartbeat" {
        LAST_HEARTBEAT.store(epoch_secs(), Ordering::Relaxed);
        send(&mut stream, "{}", "application/json");
    } else {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
    }
}

fn main() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("порт занят");
    let _ = Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", &format!("http://localhost:{}", PORT)])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
    // сторожевой поток: закрыли вкладку — heartbeat пропал — выключаемся
    LAST_HEARTBEAT.store(epoch_secs(), Ordering::Relaxed);
    thread::spawn(|| loop {
        thread::sleep(std::time::Duration::from_secs(3));
        if epoch_secs().saturating_sub(LAST_HEARTBEAT.load(Ordering::Relaxed)) > 15 {
            exit(0);
        }
    });
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            thread::spawn(move || handle(s));
        }
    }
}
