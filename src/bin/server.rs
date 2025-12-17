use actix_web::post;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use actix_web::{App, HttpResponse, HttpServer, Responder, get, middleware::Logger, web, http::header, middleware::DefaultHeaders};

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Task {
    id: String,
    command: String,
    parameters: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct CreateTaskRequest {
    command: String,
    parameters: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct CreateTaskResponse {
    id: String,
    message: String,
}

#[derive(Debug, Deserialize)]
struct DeleteTaskRequest {
    id: String,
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

/// An http post request for the main server to delete a task and remove it from the queue
#[post("/tasks/delete")]
async fn delete_tasks(
    request: web::Json<DeleteTaskRequest>,
    data: web::Data<Arc<Mutex<TaskQueue>>>,
) -> impl Responder {
    let mut queue = data.lock().unwrap();
    let delete_request = request.into_inner();

    log::info!("Attempting to delete task with id: {}", delete_request.id);
    log::info!("Queue size before deletion: {}", queue.tasks.len());

    if let Some(index) = queue.tasks.iter().position(|t| t.id == delete_request.id) {
        let removed_task = queue.tasks.remove(index);
        log::info!("Successfully deleted task: {:?}", removed_task);
        log::info!("Queue size after deletion: {}", queue.tasks.len());
        HttpResponse::Ok().json("Task deleted successfully")
    } else {
        log::warn!("Task with id '{}' not found in queue", delete_request.id);
        HttpResponse::NotFound().json("Task not found")
    }
}

/// An http post request for the main server to create a new task and add it to the queue
#[post("/tasks/create")]
async fn create_tasks(
    request: web::Json<CreateTaskRequest>,
    data: web::Data<Arc<Mutex<TaskQueue>>>,
) -> impl Responder {
    let mut queue = data.lock().unwrap();
    let task_request = request.into_inner();

    // Generate a unique ID
    let task_id = Uuid::new_v4().to_string();

    let new_task = Task {
        id: task_id.clone(),
        command: task_request.command,
        parameters: task_request.parameters,
    };

    log::info!("Creating new task with generated ID: {:?}", new_task);
    queue.tasks.push(new_task);

    log::info!("Current queue size: {}", queue.tasks.len());
    log::debug!("Current queue contents: {:?}", queue.tasks);

    let response = CreateTaskResponse {
        id: task_id,
        message: "Task created successfully".to_string(),
    };

    HttpResponse::Created().json(response)
}

/// An http get request for the main server to return any new tasks and then add them to the appropriate agent task queue
#[get("/tasks/poll/")]
async fn poll(data: web::Data<Arc<Mutex<TaskQueue>>>) -> impl Responder {
    let queue = data.lock().unwrap();

    log::info!(
        "Polling for tasks. Current queue size: {}",
        queue.tasks.len()
    );
    log::debug!("Current queue contents: {:?}", queue.tasks);

    HttpResponse::Ok().json(&queue.tasks)
}

/// An http post request to clear all tasks from the queue
#[post("/tasks/clear")]
async fn clear_tasks(data: web::Data<Arc<Mutex<TaskQueue>>>) -> impl Responder {
    let mut queue = data.lock().unwrap();
    let cleared_count = queue.tasks.len();

    log::info!("Clearing {} tasks from queue", cleared_count);
    queue.tasks.clear();
    log::info!("Queue cleared successfully");

    HttpResponse::Ok().json(format!("Cleared {} tasks from queue", cleared_count))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let task_queue = Arc::new(Mutex::new(TaskQueue::new()));
    log::info!("Initial Queue: {:#?}", task_queue.lock().unwrap());

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(task_queue.clone()))
            .wrap(DefaultHeaders::new()
                .add((header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"))
                .add((header::ACCESS_CONTROL_ALLOW_METHODS, "GET, POST, PUT, DELETE, OPTIONS"))
                .add((header::ACCESS_CONTROL_ALLOW_HEADERS, "Content-Type, Authorization")))
            .wrap(Logger::new(
                "%a \"%r\" %s %b \"%{Referer}i\" \"%{User-Agent}i\" %T",
            ))
            .service(create_tasks)
            .service(delete_tasks)
            .service(clear_tasks)
            .service(poll)
    })
    .bind(("127.0.0.1", 42068))?
    .run()
    .await
}
