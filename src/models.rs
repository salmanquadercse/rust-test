//! app/Models — a tiny Eloquent: generic tables, a query builder, and local scopes.

use std::{fmt, str::FromStr};

use crate::exceptions::AppError;

pub trait Model {
    const NAME: &'static str;
    fn id(&self) -> u64;
}

/// One in-memory "table" per model type.
#[derive(Debug)]
pub struct Table<M: Model> {
    rows: Vec<M>,
    next_id: u64,
}

impl<M: Model> Default for Table<M> {
    fn default() -> Self {
        Self { rows: Vec::new(), next_id: 1 }
    }
}

impl<M: Model> Table<M> {
    /// `Model::create([...])` — the closure receives the new id.
    pub fn create(&mut self, build: impl FnOnce(u64) -> M) -> &M {
        self.rows.push(build(self.next_id));
        self.next_id += 1;
        self.rows.last().expect("row was just pushed")
    }

    pub fn query(&self) -> Query<'_, M> {
        Query { rows: self.rows.iter().collect() }
    }

    /// `Model::findOrFail($id)`
    pub fn find_or_fail(&mut self, id: u64) -> Result<&mut M, AppError> {
        self.rows
            .iter_mut()
            .find(|m| m.id() == id)
            .ok_or(AppError::NotFound(M::NAME))
    }

    pub fn delete(&mut self, id: u64) -> Result<M, AppError> {
        let index = self
            .rows
            .iter()
            .position(|m| m.id() == id)
            .ok_or(AppError::NotFound(M::NAME))?;
        Ok(self.rows.remove(index))
    }
}

/// Query builder over borrowed rows: `tasks.query().r#where(..).order_by(..).get()`
pub struct Query<'a, M> {
    rows: Vec<&'a M>,
}

impl<'a, M> Query<'a, M> {
    pub fn r#where(mut self, predicate: impl Fn(&M) -> bool) -> Self {
        self.rows.retain(|m| predicate(m));
        self
    }

    pub fn order_by<K: Ord>(mut self, key: impl Fn(&M) -> K) -> Self {
        self.rows.sort_by_key(|m| key(m));
        self
    }

    pub fn count(&self) -> usize {
        self.rows.len()
    }

    pub fn get(self) -> Vec<&'a M> {
        self.rows
    }
}

// ---------------------------------------------------------------- Task

/// Declared high → low so `Ord` sorts most urgent first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    High,
    Medium,
    Low,
}

impl Priority {
    pub const ALL: [Priority; 3] = [Priority::High, Priority::Medium, Priority::Low];

    pub fn color(self) -> &'static str {
        match self {
            Priority::High => "#f87171",
            Priority::Medium => "#fbbf24",
            Priority::Low => "#4ade80",
        }
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Priority::High => "high",
            Priority::Medium => "medium",
            Priority::Low => "low",
        })
    }
}

impl FromStr for Priority {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Priority::ALL
            .into_iter()
            .find(|p| p.to_string() == s)
            .ok_or_else(|| format!("unknown priority `{s}`"))
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
}

impl Model for Task {
    const NAME: &'static str = "task";

    fn id(&self) -> u64 {
        self.id
    }
}

/// Local scopes (`scopePending`, ...) as an extension trait on the query builder.
pub trait TaskScopes {
    fn pending(self) -> Self;
    fn done(self) -> Self;
    fn priority(self, priority: Priority) -> Self;
}

impl TaskScopes for Query<'_, Task> {
    fn pending(self) -> Self {
        self.r#where(|t| !t.done)
    }

    fn done(self) -> Self {
        self.r#where(|t| t.done)
    }

    fn priority(self, priority: Priority) -> Self {
        self.r#where(move |t| t.priority == priority)
    }
}
