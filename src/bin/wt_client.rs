use std::env;

use tokio::io::{stdin as tokio_stdin, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use wtransport::{ClientConfig, Endpoint};
use serde::{Deserialize, Serialize};
use crossterm::style::{style, Color, Stylize};

// Minimal WebTransport client using wtransport 0.6.x API.
// Connects, opens a bidirectional stream, sends a message, and prints the echo.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let url = env::var("WT_URL").unwrap_or_else(|_| "https://localhost:4433".to_string());

    // Use default client config (uses native cert store). For self-signed dev certs,
    // add it to the OS trust store (e.g., mkcert) or run with a trusted cert.
    // Minimal default client config (uses native trust store)
    let config = ClientConfig::default();

    println!("Connecting to {url} ...");
    let connection = Endpoint::client(config)?.connect(&url).await?;

    println!("Opening bidirectional stream ...");
    // Single chat stream (await twice per docs)
    let (mut send, mut recv) = connection.open_bi().await?.await?;

    // Prompt for name
    let mut input = BufReader::new(tokio_stdin());
    print_flushed("Enter your name: ").await;
    let mut name = String::new();
    input.read_line(&mut name).await?;
    let name = name.trim().to_string();

    // Send hello
    let hello = HelloOut { kind: "hello", name: name.clone() };
    let line = serde_json::to_string(&hello)? + "\n";
    send.write_all(line.as_bytes()).await?;

    // Task: read server broadcasts and show latency
    let my_name = name.clone();
    let reader_task = tokio::spawn(async move {
        let mut acc: Vec<u8> = Vec::with_capacity(4096);
        loop {
            match read_line(&mut recv, &mut acc).await {
                Ok(Some(line)) => {
                    if let Ok(msg) = serde_json::from_str::<BroadcastMsg>(&line) {
                        // Skip own messages; they are rendered locally as [YOU]
                        if msg.name == my_name { continue; }
                        let now_ms = now_millis();
                        let latency = now_ms.saturating_sub(msg.ts);
                        let name_color = color_for(&msg.name);
                        let styled_name = msg.name.as_str().with(name_color).bold();
                        let styled_latency = style(format!("{} ms", latency)).with(color_for_latency(latency));
                        println!("[{}] {} ({})", styled_name, msg.text, styled_latency);
                    }
                }
                Ok(None) => break,
                Err(_) => break,
            }
        }
    });

    // Task: read stdin lines and send messages with timestamp
    let writer_task = tokio::spawn(async move {
        let mut input = BufReader::new(tokio_stdin());
        loop {
            let mut line = String::new();
            match input.read_line(&mut line).await {
                Ok(0) => break,
                Ok(_) => {
                    let text = line.trim_end().to_string();
                    if text.is_empty() { continue; }
                    let out = MsgOut { kind: "msg", ts: now_millis(), text: text.clone() };
                    let json = match serde_json::to_string(&out) { Ok(s) => s, Err(_) => continue } + "\n";
                    if let Err(_) = send.write_all(json.as_bytes()).await { break; }
                    // Render local echo as [YOU]: message with color
                    let you = "YOU".magenta().bold();
                    println!("[{}]: {}", you, text);
                }
                Err(_) => break,
            }
        }
    });

    let _ = tokio::join!(reader_task, writer_task);
    Ok(())
}

#[derive(Serialize)]
struct HelloOut {
    #[serde(rename = "type")] kind: &'static str,
    name: String,
}

#[derive(Serialize)]
struct MsgOut {
    #[serde(rename = "type")] kind: &'static str,
    ts: u64,
    text: String,
}

#[derive(Deserialize)]
struct BroadcastMsg { ts: u64, name: String, text: String }

async fn print_flushed(s: &str) {
    use std::io::Write;
    let _ = std::io::stdout().write_all(s.as_bytes());
    let _ = std::io::stdout().flush();
}

fn now_millis() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

async fn read_line(recv: &mut wtransport::RecvStream, acc: &mut Vec<u8>) -> Result<Option<String>, ()> {
    loop {
        if let Some(pos) = acc.iter().position(|&b| b == b'\n') {
            let line = acc.drain(..=pos).collect::<Vec<u8>>();
            let s = String::from_utf8_lossy(&line[..line.len()-1]).to_string();
            return Ok(Some(s));
        }
        let mut buf = vec![0u8; 2048];
        match recv.read(&mut buf).await {
            Ok(Some(n)) => acc.extend_from_slice(&buf[..n]),
            Ok(None) => {
                if acc.is_empty() { return Ok(None); }
                let s = String::from_utf8_lossy(acc).to_string();
                acc.clear();
                return Ok(Some(s));
            }
            Err(_) => return Err(()),
        }
    }
}

fn color_for(name: &str) -> Color {
    // Simple deterministic color choice based on name hash
    let mut h = 0u32;
    for b in name.as_bytes() { h = h.wrapping_mul(16777619) ^ (*b as u32); }
    match h % 6 {
        0 => Color::Cyan,
        1 => Color::Blue,
        2 => Color::Yellow,
        3 => Color::Green,
        4 => Color::Magenta,
        _ => Color::White,
    }
}

fn color_for_latency(ms: u64) -> Color {
    match ms {
        0..=60 => Color::Green,
        61..=150 => Color::Yellow,
        _ => Color::Red,
    }
}
