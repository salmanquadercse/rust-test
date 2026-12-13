//! Bootstrap — Laravel's `public/index.php` + `bootstrap/app.php`.

mod database;
mod exceptions;
mod models;
mod routes;
mod views;
mod http {
    pub mod controllers;
    pub mod middleware;
    pub mod requests;
}

use std::sync::{Arc, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use database::Db;

pub const APP_NAME: &str = "Rustavel Dashboard";

/// Laravel's `session()->flash(...)`.
pub enum Flash {
    Success(String),
    Errors(Vec<String>),
}

/// The "service container": everything a controller can ask for via `State`.
#[derive(Clone)]
pub struct AppState {
    db: Arc<RwLock<Db>>,
    // ponytail: one global flash slot, not per-visitor; add real sessions if this goes multi-user.
    flash: Arc<Mutex<Option<Flash>>>,
}

impl AppState {
    pub fn db(&self) -> RwLockReadGuard<'_, Db> {
        self.db.read().expect("db lock poisoned")
    }

    pub fn db_mut(&self) -> RwLockWriteGuard<'_, Db> {
        self.db.write().expect("db lock poisoned")
    }

    pub fn flash(&self, flash: Flash) {
        *self.flash.lock().expect("flash lock poisoned") = Some(flash);
    }

    pub fn take_flash(&self) -> Option<Flash> {
        self.flash.lock().expect("flash lock poisoned").take()
    }
}

#[tokio::main]
async fn main() {
    let state = AppState {
        db: Arc::new(RwLock::new(Db::seeded())),
        flash: Arc::default(),
    };

    let addr = "127.0.0.1:8001";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("cannot bind {addr}: {e}"));

    println!("{APP_NAME} running at http://{addr}");
    axum::serve(listener, routes::web(state)).await.unwrap();
}
