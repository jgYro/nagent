mod utils;
use serde::Deserialize;

use actix_web::Result;

use utils::*;

struct Agent {}

impl Agent {
    fn new() -> Agent {
        Agent {}
    }

    async fn poll(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let server = "http://127.0.0.1:42068/tasks/poll/";
        log::info!("Starting agent polling loop for server: {}", server);

        loop {
            log::info!("Sending poll request to server");
            match reqwest::get(server).await {
                Ok(response) => {
                    log::info!("Received response with status: {}", response.status());

                    // Log the raw response text first
                    let response_text = response
                        .text()
                        .await
                        .unwrap_or_else(|e| format!("Failed to read response text: {}", e));
                    log::info!("Response body: {}", response_text);

                    // Try to parse as JSON
                    if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(&response_text) {
                        if !tasks.is_empty() {
                            log::info!("Received {} tasks from server", tasks.len());
                            for task in tasks {
                                log::info!("Task - ID: {}, Command: {}, Parameters: {:?}", task.id, task.command, task.parameters);
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                match task.command.as_str() {
                                    "list_dirs" => {
                                        // Parameters could contain a specific path to list
                                        let path = task.parameters
                                            .as_ref()
                                            .and_then(|p| p.get("path"))
                                            .and_then(|p| p.as_str());

                                        if let Some(path) = path {
                                            log::info!("Listing directories for path: {}", path);
                                            // For now, we'll still use the main directories function
                                            // but could be extended to list specific path
                                        }

                                        match file_utils::list_main_directories() {
                                            Ok(dirs) => {
                                                log::info!(
                                                    "Found {} main directories: {:?}",
                                                    dirs.len(),
                                                    dirs
                                                );
                                            }
                                            Err(e) => {
                                                log::error!("Failed to list main directories: {}", e);
                                            }
                                        }
                                    },
                                    _ => {
                                        log::warn!("Unknown command: {} with parameters: {:?}", task.command, task.parameters);
                                    }
                                }
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                                // ------------------------------------------------------------------------
                            }
                        } else {
                            log::debug!("No tasks available in queue");
                        }
                    } else {
                        log::debug!("Failed to parse response as task array");
                    }
                }
                Err(e) => {
                    log::error!("Poll error: {}", e);
                    eprintln!("Poll error: {}", e);
                }
            }

            log::info!("Waiting 5 seconds before next poll");
            tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
        }
    }
}

#[derive(Debug, Deserialize)]
struct Task {
    id: String,
    command: String,
    parameters: Option<serde_json::Value>,
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let mut agent = Agent::new();

    // Run polling task directly (this will loop forever)
    if let Err(e) = agent.poll().await {
        eprintln!("Polling task failed: {}", e);
    }

    Ok(())
}
