//! routes/web.php

use axum::{
    Router, middleware,
    routing::{get, post},
};

use crate::{
    AppState,
    exceptions::AppError,
    http::{
        controllers::{DashboardController, TaskController},
        middleware::log_requests,
    },
};

pub fn web(state: AppState) -> Router {
    Router::new()
        .route("/", get(DashboardController::index))
        .route("/tasks", post(TaskController::store))
        .route("/tasks/{id}/toggle", post(TaskController::toggle))
        .route("/tasks/{id}/delete", post(TaskController::destroy))
        .fallback(async || AppError::NotFound("page"))
        .layer(middleware::from_fn(log_requests))
        .with_state(state)
}
