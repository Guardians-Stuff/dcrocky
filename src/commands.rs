use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct Command {
    pub name: String,
    pub description: String,
    pub handler: Arc<dyn Fn(Vec<String>) + Send + Sync>,
}

impl Command {
    pub fn new<F>(name: &str, description: &str, handler: F) -> Self
    where
        F: Fn(Vec<String>) + Send + Sync + 'static,
    {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            handler: Arc::new(handler),
        }
    }

    pub fn execute(&self, args: Vec<String>) {
        (self.handler)(args);
    }
}

#[derive(Clone)]
pub struct CommandManager {
    commands: Arc<Mutex<HashMap<String, Command>>>,
    prefix: String,
}

impl CommandManager {
    pub fn new(prefix: &str) -> Self {
        Self {
            commands: Arc::new(Mutex::new(HashMap::new())),
            prefix: prefix.to_string(),
        }
    }

    pub async fn register(&self, command: Command) {
        let mut commands = self.commands.lock().await;
        commands.insert(command.name.clone(), command);
    }

    pub async fn handle_message(&self, content: &str) -> bool {
        if !content.starts_with(&self.prefix) {
            return false;
        }

        let content = &content[self.prefix.len()..];
        let parts: Vec<&str> = content.split_whitespace().collect();

        if parts.is_empty() {
            return false;
        }

        let command_name = parts[0];
        let args: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();

        let commands = self.commands.lock().await;
        if let Some(command) = commands.get(command_name) {
            command.execute(args);
            return true;
        }

        false
    }

    pub async fn get_commands(&self) -> Vec<(String, String)> {
        let commands = self.commands.lock().await;
        commands
            .iter()
            .map(|(name, cmd)| (name.clone(), cmd.description.clone()))
            .collect()
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }
}
