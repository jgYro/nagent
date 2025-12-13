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
        loop {
            match reqwest::get(server).await {
                Ok(response) => {
                    if let Ok(task) = response.json::<Task>().await {
                        // Process the response here
                        println!("Poll response: ID->{}, Command->{}", task.id, task.command);
                    }
                }
                Err(e) => {
                    eprintln!("Poll error: {}", e);
                }
            }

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

#[get("/poll")]
async fn poll() -> impl Responder {
    HttpResponse::Ok().json("Polling endpoint")
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let mut agent = Agent::new();

    // Spawn polling task in a separate thread
    tokio::spawn(async move {
        if let Err(e) = agent.poll().await {
            eprintln!("Polling task failed: {}", e);
        }
    });

    // Start HTTP server
    HttpServer::new(|| {
        App::new()
            .wrap(Logger::new(
                "%a \"%r\" %s %b \"%{Referer}i\" \"%{User-Agent}i\" %T",
            ))
            .service(poll)
    })
    .bind(("127.0.0.1", 42069))?
    .run()
    .await
}
