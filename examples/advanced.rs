use dcrocky::Client;
use serde_json::json;

#[tokio::main]
async fn main() {
    let bot = Client::new("YOUR_BOT_TOKEN_HERE");

    bot.on("ready", |_data| {
        println!("╔════════════════════════════════════╗");
        println!("║  🤖 Discord Bot Ready!             ║");
        println!("║  Listening for commands...         ║");
        println!("╚════════════════════════════════════╝");
    })
    .await;

    bot.on("messageCreate", |data| {
        handle_message(&data);
    })
    .await;

    bot.on("guildCreate", |data| {
        println!("✅ Joined a new guild!");
        println!("Guild data: {}", data);
    })
    .await;

    println!("\n🚀 Starting bot...\n");
    bot.start().await;
}

fn handle_message(data: &str) {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(data) {
        if let Some(content) = value.get("d")
            .and_then(|d| d.get("content"))
            .and_then(|c| c.as_str())
        {
            println!("📨 Message received: {}", content);

            match content {
                msg if msg.starts_with("!ping") => {
                    println!("🏓 Pong!");
                }
                msg if msg.starts_with("!hello") => {
                    println!("👋 Hello there!");
                }
                msg if msg.starts_with("!help") => {
                    println!("📚 Available commands:");
                    println!("  !ping - Pong!");
                    println!("  !hello - Hello!");
                    println!("  !help - This help message");
                }
                _ => {}
            }
        }
    }
}
