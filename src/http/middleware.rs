//! app/Http/Middleware

use std::time::Instant;

use axum::{extract::Request, middleware::Next, response::Response};

pub async fn log_requests(req: Request, next: Next) -> Response {
    let (method, path) = (req.method().clone(), req.uri().path().to_owned());
    let started = Instant::now();

    let response = next.run(req).await;

    println!("{method} {path} -> {} ({:?})", response.status().as_u16(), started.elapsed());
    response
}
