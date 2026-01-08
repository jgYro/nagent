use nagent::{Agent, PollingConfig};

struct TaskAgent {
    poller: Agent,
}

impl TaskAgent {
    fn new() -> Self {
        let config = PollingConfig::default();
        Self {
            poller: Agent::new(config),
        }
    }

    async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        log::info!(
            "Starting agent polling loop for server: {}",
            self.poller.config().server_url
        );

        loop {
            log::info!("Sending poll request to server");

            match self.poller.poll().await {
                Ok(tasks) => {
                    if !tasks.is_empty() {
                        log::info!("Received {} tasks from server", tasks.len());
                        for (index, task) in tasks.iter().enumerate() {
                            log::info!(
                                "Processing task {}/{} - ID: {}, Command: {}",
                                index + 1,
                                tasks.len(),
                                task.id,
                                task.command
                            );

                            // Execute the task
                            let result = task.execute();
                            match &result {
                                nagent::CommandResult::Success(value) => {
                                    log::info!(
                                        "Task {} completed successfully: {}",
                                        task.id,
                                        serde_json::to_string_pretty(value).unwrap_or_default()
                                    );
                                }
                                nagent::CommandResult::Error(err) => {
                                    log::error!("Task {} failed: {}", task.id, err);
                                }
                            }

                            log::info!(
                                "Completed task {}/{} - ID: {}",
                                index + 1,
                                tasks.len(),
                                task.id
                            );
                        }
                        log::info!("Finished processing all {} tasks", tasks.len());
                    } else {
                        log::debug!("No tasks available in queue");
                    }
                }
                Err(e) => {
                    log::error!("Poll error: {}", e);
                }
            }

            log::info!(
                "Waiting {:?} before next poll",
                self.poller.config().poll_interval
            );
            tokio::time::sleep(self.poller.config().poll_interval).await;
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let agent = TaskAgent::new();

    // Run polling task directly (this will loop forever)
    if let Err(e) = agent.run().await {
        eprintln!("Polling task failed: {}", e);
    }

    Ok(())
}
