//! database/ — the "connection" plus `DatabaseSeeder`.

use crate::models::{Priority, Table, Task};

#[derive(Default)]
pub struct Db {
    pub tasks: Table<Task>,
}

impl Db {
    /// `php artisan db:seed`
    pub fn seeded() -> Self {
        let mut db = Self::default();
        let seeds = [
            ("Ship the dashboard", Priority::High, false),
            ("Write the README", Priority::Medium, false),
            ("Set up CI", Priority::High, true),
            ("Pick a logo", Priority::Low, false),
            ("Learn lifetimes", Priority::Medium, true),
        ];
        for (title, priority, done) in seeds {
            db.tasks.create(|id| Task { id, title: title.into(), priority, done });
        }
        db
    }
}
