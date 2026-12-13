//! app/Http/Controllers

use std::collections::HashMap;

use axum::{
    Form,
    extract::{Path, Query, State},
    response::{Html, Redirect},
};

use crate::{
    AppState, Flash,
    exceptions::AppError,
    http::requests::{STORE_TASK, validate},
    models::{Priority, Task, TaskScopes},
    views,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
    All,
    Pending,
    Done,
    High,
}

impl Filter {
    pub const ALL: [Filter; 4] = [Filter::All, Filter::Pending, Filter::Done, Filter::High];

    pub fn slug(self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Pending => "pending",
            Filter::Done => "done",
            Filter::High => "high",
        }
    }

    fn from_query(slug: Option<&str>) -> Self {
        Self::ALL.into_iter().find(|f| Some(f.slug()) == slug).unwrap_or(Filter::All)
    }
}

pub struct Stats {
    pub total: usize,
    pub done: usize,
    pub high_open: usize,
}

impl Stats {
    pub fn pending(&self) -> usize {
        self.total - self.done
    }

    pub fn percent_done(&self) -> usize {
        (self.done * 100).checked_div(self.total).unwrap_or(0)
    }
}

pub struct DashboardController;

impl DashboardController {
    pub async fn index(
        State(app): State<AppState>,
        Query(params): Query<HashMap<String, String>>,
    ) -> Html<String> {
        let filter = Filter::from_query(params.get("filter").map(String::as_str));
        let db = app.db();
        let tasks = &db.tasks;

        let stats = Stats {
            total: tasks.query().count(),
            done: tasks.query().done().count(),
            high_open: tasks.query().pending().priority(Priority::High).count(),
        };

        let list = match filter {
            Filter::All => tasks.query(),
            Filter::Pending => tasks.query().pending(),
            Filter::Done => tasks.query().done(),
            Filter::High => tasks.query().priority(Priority::High),
        }
        .order_by(|t| (t.done, t.priority, t.id))
        .get();

        views::dashboard(&stats, &list, filter, app.take_flash())
    }
}

pub struct TaskController;

impl TaskController {
    pub async fn store(State(app): State<AppState>, Form(input): Form<HashMap<String, String>>) -> Redirect {
        let flash = match validate(&input, STORE_TASK) {
            Ok(()) => {
                let title = input["title"].trim().to_owned();
                let priority: Priority = input["priority"].parse().expect("checked by `in:` rule");
                let mut db = app.db_mut();
                let task = db.tasks.create(|id| Task { id, title, priority, done: false });
                Flash::Success(format!("Created “{}”.", task.title))
            }
            Err(errors) => Flash::Errors(errors),
        };
        app.flash(flash);
        Redirect::to("/")
    }

    pub async fn toggle(State(app): State<AppState>, Path(id): Path<u64>) -> Result<Redirect, AppError> {
        let message = {
            let mut db = app.db_mut();
            let task = db.tasks.find_or_fail(id)?;
            task.done = !task.done;
            let verb = if task.done { "Completed" } else { "Reopened" };
            format!("{verb} “{}”.", task.title)
        }; // write lock released here
        app.flash(Flash::Success(message));
        Ok(Redirect::to("/"))
    }

    pub async fn destroy(State(app): State<AppState>, Path(id): Path<u64>) -> Result<Redirect, AppError> {
        let Task { title, .. } = app.db_mut().tasks.delete(id)?;
        app.flash(Flash::Success(format!("Deleted “{title}”.")));
        Ok(Redirect::to("/"))
    }
}
