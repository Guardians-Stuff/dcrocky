use dcrocky::Client;

#[tokio::main]
async fn main() {
    let bot = Client::new("YOUR_BOT_TOKEN_HERE");

    bot.on("messageCreate", |data| {
        println!("Message event: {}", data);
    }).await;

    bot.on("ready", |data| {
        println!("Bot is ready! {}", data);
    }).await;

    bot.start().await;
}