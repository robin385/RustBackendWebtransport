//! Broadcast chat server over WebTransport (wtransport 0.6.x API).
//! - Each client opens one bidirectional stream.
//! - First line must be a JSON hello: {"type":"hello","name":"<name>"}\n
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

pub async fn run(cert_path: &str, key_path: &str, bind_addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use wtransport::{Endpoint, Identity, ServerConfig};

    // Determine port from bind_addr like "0.0.0.0:4433" or fallback to 4433
    let port: u16 = bind_addr
        .rsplit_once(':')
        .and_then(|(_, p)| p.parse::<u16>().ok())
        .unwrap_or(4433);

    // Load identity from PEM files per docs (async)
    let identity = Identity::load_pemfiles(cert_path, key_path).await?;

    let server_config = ServerConfig::builder()
        .with_bind_default(port)
        .with_identity(identity)
        .build();

    let server = Endpoint::server(server_config)?;
    println!("WebTransport listening on {bind_addr}");

    // Global broadcast channel (JSON lines)
    let (tx, _) = broadcast::channel::<String>(1024);
    let tx = Arc::new(tx);

    loop {
        let incoming_session = server.accept().await;
        let tx = tx.clone();
        tokio::spawn(async move {
            match incoming_session.await {
                Ok(incoming_request) => {
                    if let Ok(connection) = incoming_request.accept().await {
                        // Accept the first bidirectional stream as the client's channel
                        match connection.accept_bi().await {
                            Ok((mut send, mut recv)) => {
                                // Read the first line as hello JSON
                                let mut read_buf: Vec<u8> = Vec::with_capacity(4096);
                                let name = match read_line(&mut recv, &mut read_buf).await {
                                    Ok(Some(line)) => parse_hello_name(&line).unwrap_or_else(|| "anon".to_string()),
                                    _ => "anon".to_string(),
                                };

                                // Writer task: subscribe to broadcast and forward to this client
                                let mut rx = tx.subscribe();
                                let mut send_clone = send;
                                let writer = tokio::spawn(async move {
                                    while let Ok(msg) = rx.recv().await {
                                        if send_clone.write_all(msg.as_bytes()).await.is_err() { break; }
                                        if send_clone.write_all(b"\n").await.is_err() { break; }
                                    }
                                    let _ = send_clone.finish().await;
                                });

                                // Reader: read messages from client, broadcast as JSON
                                let reader_tx = tx.clone();
                                let reader = tokio::spawn(async move {
                                    let mut buf_acc: Vec<u8> = read_buf; // continue using buffer
                                    while let Ok(opt_line) = read_line(&mut recv, &mut buf_acc).await {
                                        match opt_line {
                                            Some(line) => {
                                                if let Some(msg) = parse_client_msg(&name, &line) {
                                                    let _ = reader_tx.send(msg);
                                                }
                                            }
                                            None => break, // EOF
                                        }
                                    }
                                });

                                let _ = tokio::join!(writer, reader);
                            }
                            Err(_e) => {}
                        }
                    }
                }
                Err(_e) => {}
            }
        });
    }
}

// Read a single line (ending with '\n'), accumulating partial reads.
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

#[derive(Serialize, Deserialize)]
struct ClientMsgIn {
    #[serde(rename = "type")] kind: String,
    #[serde(default)] name: String,
    #[serde(default)] text: String,
    #[serde(default)] ts: u64,
}

#[derive(Serialize, Deserialize)]
struct BroadcastMsg {
    ts: u64,
    name: String,
    text: String,
}

fn parse_hello_name(line: &str) -> Option<String> {
    let Ok(v) = serde_json::from_str::<ClientMsgIn>(line) else { return None; };
    if v.kind == "hello" { Some(v.name) } else { None }
}

fn parse_client_msg(name: &str, line: &str) -> Option<String> {
    let Ok(v) = serde_json::from_str::<ClientMsgIn>(line) else { return None; };
    if v.kind == "msg" {
        let out = BroadcastMsg { ts: v.ts, name: name.to_string(), text: v.text };
        serde_json::to_string(&out).ok()
    } else {
        None
    }
}
