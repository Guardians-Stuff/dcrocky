pub struct RestManager {
    token: String, 
    client: reqwest::Client,
}

impl RestManager {
    pub fn new(token: String) -> Self {
        Self {
            token,
            client: reqwest::Client::new(),
        }
    }

    pub async fn get_request(&self, path: &str) -> Result<reqwest::Response, reqwest::Error> {
        let url = format!("https://discord.com/api/v10{}", path);
        self.client.get(url)
            .header("Authorization", format!("Bot {}", self.token))
            .send()
            .await
    }

    pub async fn post_request(&self, path: &str, body: serde_json::Value) -> Result<reqwest::Response, reqwest::Error> {
        let url = format!("https://discord.com/api/v10{}", path);
        self.client.post(url)
            .header("Authorization", format!("Bot {}", self.token))
            .json(&body)
            .send()
            .await
    }
}