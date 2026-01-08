use actix_web::{
    get, http::header, middleware::DefaultHeaders, middleware::Logger, post, web, App,
    HttpResponse, HttpServer, Responder,
};
use nagent::{CreateTaskRequest, CreateTaskResponse, DeleteTaskRequest, Task, TaskQueue};
use std::sync::Arc;
use uuid::Uuid;

/// An http post request to delete a task from the queue
#[post("/tasks/delete")]
async fn delete_tasks(
    request: web::Json<DeleteTaskRequest>,
    data: web::Data<Arc<TaskQueue>>,
) -> impl Responder {
    let delete_request = request.into_inner();

    log::info!("Attempting to delete task with id: {}", delete_request.id);
    log::info!("Queue size before deletion: {}", data.len());

    if let Some(removed_task) = data.remove(&delete_request.id) {
        log::info!("Successfully deleted task: {:?}", removed_task);
        log::info!("Queue size after deletion: {}", data.len());
        HttpResponse::Ok().json("Task deleted successfully")
    } else {
        log::warn!("Task with id '{}' not found in queue", delete_request.id);
        HttpResponse::NotFound().json("Task not found")
    }
}

/// An http post request to create a new task and add it to the queue
#[post("/tasks/create")]
async fn create_tasks(
    request: web::Json<CreateTaskRequest>,
    data: web::Data<Arc<TaskQueue>>,
) -> impl Responder {
    let task_request = request.into_inner();

    // Generate a unique ID
    let task_id = Uuid::new_v4().to_string();

    let new_task = Task::with_id(&task_id, task_request.command);

    log::info!("Creating new task with generated ID: {:?}", new_task);
    data.push(new_task);

    log::info!("Current queue size: {}", data.len());

    let response = CreateTaskResponse {
        id: task_id,
        message: "Task created successfully".to_string(),
    };

    HttpResponse::Created().json(response)
}

/// An http get request to poll for tasks in the queue
#[get("/tasks/poll/")]
async fn poll(data: web::Data<Arc<TaskQueue>>) -> impl Responder {
    log::info!("Polling for tasks. Current queue size: {}", data.len());
    let tasks = data.get_all();
    log::debug!("Current queue contents: {:?}", tasks);

    HttpResponse::Ok().json(tasks)
}

/// An http post request to clear all tasks from the queue
#[post("/tasks/clear")]
async fn clear_tasks(data: web::Data<Arc<TaskQueue>>) -> impl Responder {
    let cleared_count = data.clear();

    log::info!("Cleared {} tasks from queue", cleared_count);

    HttpResponse::Ok().json(format!("Cleared {} tasks from queue", cleared_count))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let task_queue = Arc::new(TaskQueue::new());
    log::info!("Task queue initialized, size: {}", task_queue.len());

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(task_queue.clone()))
            .wrap(
                DefaultHeaders::new()
                    .add((header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"))
                    .add((
                        header::ACCESS_CONTROL_ALLOW_METHODS,
                        "GET, POST, PUT, DELETE, OPTIONS",
                    ))
                    .add((
                        header::ACCESS_CONTROL_ALLOW_HEADERS,
                        "Content-Type, Authorization",
                    )),
            )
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
