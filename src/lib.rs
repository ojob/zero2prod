use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, dev::Server, web};

pub fn run(addr: &str, port: &str) -> Result<Server, std::io::Error> {
    let route = format!("{addr}:{port}");
    let server = HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(greet))
            .route("/name", web::get().to(greet))
            .route("/health_check", web::get().to(health_check))
    })
    .bind(route)?
    .run();
    Ok(server)
}

async fn health_check() -> impl Responder {
    HttpResponse::Ok()
}

async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}!", &name)
}
