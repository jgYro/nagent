use crate::types::Task;
use std::time::Duration;

/// Configuration for agent polling behavior
#[derive(Debug, Clone)]
pub struct PollingConfig {
    pub server_url: String,
    pub poll_interval: Duration,
}

impl Default for PollingConfig {
    fn default() -> Self {
        Self {
            server_url: "http://127.0.0.1:42068".to_string(),
            poll_interval: Duration::from_secs(5),
        }
    }
}

impl PollingConfig {
    pub fn new(server_url: impl Into<String>) -> Self {
        Self {
            server_url: server_url.into(),
            ..Default::default()
        }
    }

    pub fn with_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }
}

/// Agent that polls a server for tasks
pub struct Agent {
    config: PollingConfig,
}

impl Agent {
    pub fn new(config: PollingConfig) -> Self {
        Self { config }
    }

    /// Poll the server for tasks
    pub async fn poll(&self) -> Result<Vec<Task>, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!("{}/tasks/poll/", self.config.server_url);
        let response = reqwest::get(&url).await?;
        let response_text = response.text().await?;

        let tasks: Vec<Task> = serde_json::from_str(&response_text)?;
        Ok(tasks)
    }

    /// Get the polling configuration
    pub fn config(&self) -> &PollingConfig {
        &self.config
    }
}
