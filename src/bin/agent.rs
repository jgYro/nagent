use core::time;
use std::thread::sleep;

use actix_web::post;
use serde::Deserialize;

use actix_web::{App, HttpResponse, HttpServer, Responder, Result, get, middleware::Logger, web};

struct Agent {
    queue: TaskQueue,
}

impl Agent {
    fn new() -> Agent {
        let queue = TaskQueue::new();

        Agent { queue }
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
                    let response_text = response.text().await.unwrap_or_else(|e| {
                        format!("Failed to read response text: {}", e)
                    });
                    log::info!("Response body: {}", response_text);

                    // Try to parse as JSON
                    if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(&response_text) {
                        if !tasks.is_empty() {
                            log::info!("Received {} tasks from server", tasks.len());
                            for task in tasks {
                                log::info!("Task - ID: {}, Command: {}", task.id, task.command);
                                println!(
                                    "Poll response: ID->{}, Command->{}",
                                    task.id, task.command
                                );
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
}

#[derive(Debug, Deserialize)]
struct TaskQueue {
    tasks: Vec<Task>,
}

impl TaskQueue {
    fn new() -> TaskQueue {
        let tasks = vec![];

        TaskQueue { tasks }
    }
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
