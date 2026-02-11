use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use serde_json::json;
use std::time::Duration;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::Mutex;

pub type EventCallback = Arc<dyn Fn(String) + Send + Sync>;

pub async fn shard_connect(
    token: String,
    event_handlers: Arc<Mutex<HashMap<String, Vec<EventCallback>>>>,
) {
    let url = "wss://gateway.discord.gg/?v=10&encoding=json";
    match connect_async(url).await {
        Ok((ws_stream, _)) => {
            let (mut write, mut read) = ws_stream.split();

            let identify = json!({
                "op": 2,
                "d": {
                    "token": token.clone(),
                    "intents": 513,
                    "properties": { "$os": "windows", "$browser": "dcrocky", "$device": "dcrocky" }
                }
            });

            if let Err(e) = write.send(Message::Text(identify.to_string())).await {
                eprintln!("Failed to send identify: {}", e);
                return;
            }
            println!("✓ Successfully Identified with Gateway");

            let write_clone = Arc::new(Mutex::new(write));
            let write_for_heartbeat = Arc::clone(&write_clone);

            tokio::spawn(async move {
                let mut interval = tokio::time::interval(Duration::from_secs(41));
                loop {
                    interval.tick().await;
                    let mut w = write_for_heartbeat.lock().await;
                    let heartbeat = json!({
                        "op": 1,
                        "d": null
                    });
                    if let Err(_) = w.send(Message::Text(heartbeat.to_string())).await {
                        break;
                    }
                }
            });

            while let Some(msg) = read.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        if let Ok(payload) = serde_json::from_str::<serde_json::Value>(&text) {
                            if let Some(event_type) = payload.get("t").and_then(|v| v.as_str()) {
                                if let Some(handlers) = event_handlers.lock().await.get(event_type) {
                                    for handler in handlers.iter() {
                                        handler(text.clone());
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }
        }
        Err(e) => eprintln!("Failed to connect to gateway: {}", e),
    }
}