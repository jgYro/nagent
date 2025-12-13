use actix_web::post;
use serde::Deserialize;

use actix_web::{App, HttpResponse, HttpServer, Responder, Result, get, middleware::Logger, web};

#[derive(Debug, Deserialize)]
struct HelixState {
    language: String,
    cursor_line: String,
    cursor_column: String,
    file: String,
}

#[post("/helix/")]
async fn parse(hx: Result<web::Json<HelixState>>) -> impl Responder {
    match hx {
        Ok(data) => {
            println!("POST /helix/ request data: {:#?}", &*data);
            HttpResponse::Ok().body(format!("{:#?}", data))
        }
        Err(e) => {
            println!("Failed to parse JSON: {:?}", e);
            HttpResponse::BadRequest().body(format!("JSON parse error: {}", e))
        }
    }
}

#[get("/hello/{name}")]
async fn greet(name: web::Path<String>) -> impl Responder {
    format!("Hello {name}!")
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::new(
                "%a \"%r\" %s %b \"%{Referer}i\" \"%{User-Agent}i\" %T",
            ))
            .service(greet)
            .service(parse)
    })
    .bind(("127.0.0.1", 42069))?
    .run()
    .await
}
