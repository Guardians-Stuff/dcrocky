use dcrocky::{Client, Command, CommandManager};

#[tokio::main]
async fn main() {
    println!("╔════════════════════════════════════╗");
    println!("║  🤖 Discord Bot - Command Manager  ║");
    println!("║  Type !help for available commands ║");
    println!("╚════════════════════════════════════╝\n");

    let bot = Client::new("YOUR_BOT_TOKEN_HERE");

    let command_manager = CommandManager::new("!");

    let ping_cmd = Command::new("ping", "Ping the bot", |_args| {
        println!("🏓 Pong!");
    });
    command_manager.register(ping_cmd).await;

    let hello_cmd = Command::new("hello", "Say hello", |args| {
        if args.is_empty() {
            println!("👋 Hello there!");
        } else {
            println!("👋 Hello {}!", args.join(" "));
        }
    });
    command_manager.register(hello_cmd).await;

    let help_prefix = "!".to_string();
    let help_cmd = Command::new("help", "Show available commands", move |_args| {
        println!("📚 Available Commands:");
        println!("  {}ping - Ping the bot", help_prefix);
        println!("  {}hello [name] - Say hello", help_prefix);
        println!("  {}help - Show this message", help_prefix);
    });
    command_manager.register(help_cmd).await;

    bot.on("ready", |_data| {
        println!("✅ Bot is ready!");
        println!("Waiting for messages...\n");
    })
    .await;

    let cmd_mgr = command_manager.clone();
    bot.on("messageCreate", move |data| {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&data) {
            if let Some(content) = value
                .get("d")
                .and_then(|d| d.get("content"))
                .and_then(|c| c.as_str())
            {
                println!("📨 {}", content);
            }
        }
    })
    .await;

    println!("🚀 Starting bot...\n");
    bot.start().await;
}
