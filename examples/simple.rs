use dcrocky::Client;

#[tokio::main]
async fn main() {
    println!("🔄 Initializing Discord bot...");

    let bot = Client::new("YOUR_BOT_TOKEN_HERE");

    bot.on("ready", |_data| {
        println!("✅ Bot is ready and connected!");
    })
    .await;

    bot.on("messageCreate", |data| {
        println!("📨 Received message: {}", data);
    })
    .await;

    println!("🚀 Connecting to Discord...\n");
    bot.start().await;

    println!("Bot is running! Press Ctrl+C to stop.");
}
