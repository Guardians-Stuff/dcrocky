pub mod models;
pub mod commands;
mod rest;
mod gateway;

use std::sync::Arc;
use tokio::sync::Mutex;
use std::collections::HashMap;
use serde_json::json;

pub use models::{User, Message, Ready, GatewayPayload};
pub use commands::{Command, CommandManager};

type EventCallback = Arc<dyn Fn(String) + Send + Sync>;

pub struct Client {
    token: String,
    rest: rest::RestManager,
    event_handlers: Arc<Mutex<HashMap<String, Vec<EventCallback>>>>,
}

impl Client {
    pub fn new(token: &str) -> Self {
        Self {
            token: token.to_string(),
            rest: rest::RestManager::new(token.to_string()),
            event_handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn on<F>(&self, event: &str, callback: F)
    where
        F: Fn(String) + Send + Sync + 'static,
    {
        let mut handlers = self.event_handlers.lock().await;
        let callback = Arc::new(callback);
        handlers
            .entry(event.to_string())
            .or_insert_with(Vec::new)
            .push(callback);
    }

    pub async fn get_user(&self, id: &str) -> Result<User, Box<dyn std::error::Error>> {
        let res = self.rest.get_request(&format!("/users/{}", id)).await?;
        let body = res.json::<User>().await?;
        Ok(body)
    }

    pub async fn send_message(&self, channel_id: &str, content: &str) -> Result<Message, Box<dyn std::error::Error>> {
        let body = json!({
            "content": content
        });
        let res = self.rest.post_request(&format!("/channels/{}/messages", channel_id), body).await?;
        let message = res.json::<Message>().await?;
        Ok(message)
    }

    pub async fn start(&self) {
        let handlers = Arc::clone(&self.event_handlers);
        let token = self.token.clone();
        
        println!("🤖 Starting Discord bot...");
        gateway::shard_connect(token, handlers).await;
    }
}