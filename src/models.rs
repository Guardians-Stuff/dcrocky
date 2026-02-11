use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct User {
    pub id: String, 
    pub username: String, 
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GatewayPayload {
    pub op: u8,
    pub d: Option<serde_json::Value>,
    pub t: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Message {
    pub id: String,
    pub author: User,
    pub content: String,
    pub channel_id: String,
    pub guild_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Ready {
    pub v: u32,
    pub user: User,
}