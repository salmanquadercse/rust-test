# Rustavel Dashboard — শেখার গাইড (বাংলা)

এই প্রজেক্টে একটা ছোট Task Dashboard বানানো হয়েছে **Rust + axum** দিয়ে, কিন্তু ফোল্ডার আর কোড সাজানো হয়েছে **Laravel**-এর মতো করে।
এই গাইডে প্রতিটা ফাইল, পুরো request-এর যাত্রা, আর কোডে ব্যবহার করা সব Rust concept বাংলায় ব্যাখ্যা করা আছে — সাথে আসল কোড থেকে উদাহরণ।

চালাতে:

```bash
cargo run      # http://127.0.0.1:8001
cargo test     # validation-এর test চালাবে
```

---

## ১. ফোল্ডার structure — Laravel-এর সাথে তুলনা

| Laravel | এই প্রজেক্টে | কাজ কী |
|---|---|---|
| `public/index.php`, `bootstrap/app.php` | [src/main.rs](src/main.rs) | অ্যাপ চালু করে, `AppState` (service container) বানায় |
| `routes/web.php` | [src/routes.rs](src/routes.rs) | কোন URL কোন controller-এ যাবে |
| `app/Http/Controllers` | [src/http/controllers.rs](src/http/controllers.rs) | request নেয়, model থেকে ডেটা আনে, view ফেরত দেয় |
| `app/Http/Middleware` | [src/http/middleware.rs](src/http/middleware.rs) | প্রতিটা request log করে |
| `app/Http/Requests` (FormRequest) | [src/http/requests.rs](src/http/requests.rs) | ফর্মের ইনপুট validate করে |
| `app/Models` (Eloquent) | [src/models.rs](src/models.rs) | `Task` model, query builder, scopes |
| `database/seeders` | [src/database.rs](src/database.rs) | শুরুতে কিছু নমুনা task ঢোকায় |
| `app/Exceptions/Handler.php` | [src/exceptions.rs](src/exceptions.rs) | error হলে 404 পেজ দেখায় |
| `resources/views` (Blade) | [src/views.rs](src/views.rs) | HTML বানায় |

> **পার্থক্য:** Laravel-এ ডেটা থাকে MySQL-এ। এখানে ডেটা থাকে **memory-তে** (একটা `Vec`-এ), তাই সার্ভার বন্ধ করলে সব মুছে যায়।

---

## ২. একটা request-এর যাত্রা (Request Lifecycle)

ধরো তুমি ফর্মে নতুন task লিখে **Add task** চাপলে:

```
Browser  ──POST /tasks──▶  log_requests (middleware)
                               │
                               ▼
                         routes.rs → TaskController::store
                               │
                               ├─ validate(&input, STORE_TASK)   (requests.rs)
                               ├─ db.tasks.create(...)           (models.rs)
                               ├─ app.flash(Flash::Success(..))  (main.rs)
                               ▼
                         Redirect::to("/")   → 303
Browser  ──GET /──▶  DashboardController::index
                               ├─ tasks.query().pending()...     (models.rs)
                               ▼
                         views::dashboard(...)  → HTML           (views.rs)
```

এটাই Laravel-এর **Post/Redirect/Get** pattern — `return redirect('/')->with('success', '...')` এর মতো।

---

## ৩. Rust concept — একটা একটা করে

### ৩.১ Module system — `mod`, `pub`, `use`

[src/main.rs](src/main.rs)-এ:

```rust
mod database;          // src/database.rs ফাইলটা লোড করে
mod models;
mod http {             // ফোল্ডারের জন্য inline module
    pub mod controllers;   // src/http/controllers.rs
    pub mod middleware;
    pub mod requests;
}
```

- `mod x;` মানে "x.rs ফাইলটা এই প্রজেক্টের অংশ"। PHP-র মতো autoload নেই — নিজে ঘোষণা করতে হয়।
- `pub` না দিলে জিনিসটা **private** — বাইরের module থেকে দেখা যাবে না।
- `use crate::models::Task;` — PHP-র `use App\Models\Task;` এর মতো। `crate` মানে প্রজেক্টের root।

---

### ৩.২ `const` আর `&'static str`

```rust
pub const APP_NAME: &str = "Rustavel Dashboard";
```

- `const` = compile time-এ ঠিক হয়ে যাওয়া মান, কখনো বদলায় না (Laravel-এর `config('app.name')` এর মতো, কিন্তু fixed)।
- `&str` = string-এর একটা **borrowed** অংশ। `&'static str` মানে এই string পুরো প্রোগ্রাম চলা পর্যন্ত বেঁচে থাকবে (কারণ এটা binary-র ভেতরেই লেখা)।

`requests.rs`-এ const slice:

```rust
pub type Rules = &'static [(&'static str, &'static str)];   // type alias

pub const STORE_TASK: Rules = &[
    ("title", "required|min:3|max:80"),
    ("priority", "required|in:high,medium,low"),
];
```

- `type Rules = ...` — লম্বা type-এর ছোট নাম (**type alias**)।
- `[(A, B)]` — tuple-এর slice।

---

### ৩.৩ `String` বনাম `&str`

| | `String` | `&str` |
|---|---|---|
| মালিকানা | নিজের (owned), heap-এ থাকে | ধার করা (borrowed) |
| বদলানো যায়? | হ্যাঁ | না |
| উদাহরণ | `task.title` | `"hello"`, `&task.title` |

রূপান্তর:

```rust
let title = input["title"].trim().to_owned();   // &str → String
title.into()                                    // &str → String (database.rs)
params.get("filter").map(String::as_str)        // Option<&String> → Option<&str>
```

---

### ৩.৪ `struct` — ডেটার আকার

```rust
#[derive(Debug, Clone)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
}
```

- Laravel model-এর `$fillable` কলামগুলোর মতো, কিন্তু প্রতিটা field-এর **type নির্দিষ্ট**।
- `#[derive(Debug, Clone)]` — compiler নিজে থেকে `Debug` (print করা যায়) আর `Clone` (কপি বানানো যায়) লিখে দেয়।

**Unit struct** — কোনো field নেই, শুধু নাম (controller গুছিয়ে রাখার জন্য):

```rust
pub struct DashboardController;
pub struct TaskController;
```

---

### ৩.৫ `enum` — কয়েকটার মধ্যে একটা

সাধারণ enum:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority { High, Medium, Low }
```

- `PartialOrd, Ord` derive করায় `High < Medium < Low` — ঘোষণার ক্রম অনুযায়ী। তাই sort করলে High আগে আসে।
- `Copy` — ছোট মান, পাঠালে move না হয়ে কপি হয়।

**ডেটা-সহ enum** (Rust-এর অন্যতম শক্তিশালী জিনিস):

```rust
pub enum Flash {
    Success(String),        // একটা message
    Errors(Vec<String>),    // অনেকগুলো error
}
```

PHP-তে এটা করতে হলে array + `type` key লাগত। Rust-এ compiler নিশ্চিত করে তুমি দুটো case-ই handle করেছ।

---

### ৩.৬ `impl` — method লেখা

```rust
impl Stats {
    pub fn pending(&self) -> usize {          // method: self লাগে
        self.total - self.done
    }
}

impl Filter {
    fn from_query(slug: Option<&str>) -> Self { ... }   // associated fn: self নেই
}
```

| ধরন | ডাকা হয় | PHP-তে |
|---|---|---|
| `fn x(&self)` | `stats.pending()` | `$stats->pending()` |
| `fn x(&mut self)` | `table.create(..)` (বদলায়) | — |
| `fn x()` (self নেই) | `Filter::from_query(..)` | `Filter::fromQuery()` (static) |

`Self` = এই type নিজেই।

---

### ৩.৭ Trait — interface-এর মতো

**নিজের trait**, associated const সহ ([src/models.rs](src/models.rs)):

```rust
pub trait Model {
    const NAME: &'static str;   // প্রতিটা model-এর নিজের নাম
    fn id(&self) -> u64;
}

impl Model for Task {
    const NAME: &'static str = "task";
    fn id(&self) -> u64 { self.id }
}
```

**Standard library-র trait implement করা:**

| Trait | কোথায় | কী সুবিধা দেয় |
|---|---|---|
| `Display` | `Priority`, `AppError` | `format!("{priority}")`, `.to_string()` কাজ করে |
| `FromStr` | `Priority` | `"high".parse::<Priority>()` কাজ করে |
| `Default` | `Table<M>`, `Db` (derive) | `Table::default()` / `Db::default()` |
| `std::error::Error` | `AppError` | এটাকে আসল error হিসেবে চেনা যায় |
| `IntoResponse` (axum) | `AppError` | handler থেকে সরাসরি error return করলে 404 পেজ হয়ে যায় |

```rust
impl FromStr for Priority {
    type Err = String;                       // associated type
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Priority::ALL.into_iter()
            .find(|p| p.to_string() == s)
            .ok_or_else(|| format!("unknown priority `{s}`"))
    }
}
```

---

### ৩.৮ Generics + trait bound

```rust
pub struct Table<M: Model> {   // M যেকোনো type, কিন্তু Model হতে হবে
    rows: Vec<M>,
    next_id: u64,
}
```

একটাই `Table` কোড — `Table<Task>`, ভবিষ্যতে `Table<User>` — সবার জন্য কাজ করবে। Laravel-এ সব model `Model` class extend করে; Rust-এ inheritance নেই, তাই **generic + trait** দিয়ে একই কাজ।

Generic function:

```rust
pub fn order_by<K: Ord>(mut self, key: impl Fn(&M) -> K) -> Self
```

`K` যেকোনো sort করা যায় এমন type — `u64`, `bool`, এমনকি tuple `(bool, Priority, u64)`।

---

### ৩.৯ Ownership আর Borrowing (Rust-এর মূল কথা)

নিয়ম তিনটা:
1. প্রতিটা মানের **একজন মালিক**।
2. অনেকে একসাথে **পড়তে** পারে (`&T`), অথবা **একজন** লিখতে পারে (`&mut T`) — দুটো একসাথে না।
3. মালিক scope থেকে বের হলে মান মুছে যায় (drop)।

কোডে:

```rust
pub fn create(&mut self, ...) -> &M      // নিজেকে বদলাবে, তাই &mut self
pub fn query(&self) -> Query<'_, M>      // শুধু পড়বে, তাই &self
pub fn delete(&mut self, id: u64) -> Result<M, AppError>   // M ফেরত দেয় = মালিকানা দিয়ে দেয়
```

`destroy`-এ মুছে ফেলা task-এর মালিকানা নিয়ে title বের করা:

```rust
let Task { title, .. } = app.db_mut().tasks.delete(id)?;
```

---

### ৩.১০ Lifetime — `'a`

```rust
pub struct Query<'a, M> {
    rows: Vec<&'a M>,     // table-এর row গুলোর reference
}
```

`Query` নিজে ডেটা কপি করে না, শুধু table-এর row-গুলোকে **ধার** নেয়। `'a` বলে দেয়: "যতক্ষণ table বেঁচে আছে, ততক্ষণই এই Query ব্যবহার করা যাবে।" এতে কপি ছাড়াই দ্রুত filter/sort হয়, আর dangling pointer হওয়া অসম্ভব।

`'_` = "lifetime টা compiler নিজে বুঝে নাও" (`Query<'_, M>`)।

---

### ৩.১১ Extension trait — Laravel-এর Local Scope

Laravel-এ:

```php
public function scopePending($query) { return $query->where('done', false); }
Task::query()->pending()->get();
```

Rust-এ — অন্য কারো type-এ নতুন method যোগ করার উপায় হলো trait:

```rust
pub trait TaskScopes {
    fn pending(self) -> Self;
    fn done(self) -> Self;
    fn priority(self, priority: Priority) -> Self;
}

impl TaskScopes for Query<'_, Task> {
    fn pending(self) -> Self { self.r#where(|t| !t.done) }
    ...
}

// ব্যবহার (controllers.rs):
tasks.query().pending().priority(Priority::High).count()
```

এই scope গুলো **শুধু** `Query<Task>`-এ আছে — অন্য model-এর query-তে ভুল করে ডাকলে compile হবে না।

---

### ৩.১২ Raw identifier — `r#where`

`where` Rust-এর keyword (generic bound লেখায় লাগে), তাই সরাসরি function-এর নাম দেওয়া যায় না। `r#` লাগালে keyword-কেও নাম হিসেবে ব্যবহার করা যায়:

```rust
pub fn r#where(mut self, predicate: impl Fn(&M) -> bool) -> Self
tasks.query().r#where(|t| t.done)
```

---

### ৩.১৩ Closure — `|x| ...`

PHP-র `fn($t) => !$t->done` এর মতো।

| Trait | মানে | কোথায় |
|---|---|---|
| `Fn` | বারবার ডাকা যায়, কিছু বদলায় না | `r#where`, `order_by` |
| `FnOnce` | একবারই ডাকা যায় (ভেতরের মান move করতে পারে) | `Table::create` — `title` String টা task-এ চলে যায় |
| `move` | বাইরের মান closure-এর ভেতরে নিয়ে নেয় | `self.r#where(move \|t\| t.priority == priority)` |

```rust
db.tasks.create(|id| Task { id, title, priority, done: false });
//               ^^ closure নতুন id পায়, Task বানিয়ে ফেরত দেয়
```

`impl Fn(&M) -> bool` = "যেকোনো closure যেটা `&M` নিয়ে `bool` দেয়" (argument position-এ `impl Trait`)।

---

### ৩.১৪ `Option` আর `Result` — null আর exception ছাড়া

Rust-এ `null` নেই, exception নেই। তার বদলে:

- `Option<T>` = `Some(মান)` অথবা `None`
- `Result<T, E>` = `Ok(মান)` অথবা `Err(error)`

কোডে ব্যবহার করা helper গুলো:

| কোড | মানে |
|---|---|
| `.find(..).ok_or(AppError::NotFound(..))` | `Option` → `Result` (না পেলে error) |
| `?` | `Err` হলে সাথে সাথে function থেকে return — Laravel-এর `findOrFail` এর মতো |
| `.unwrap_or(Filter::All)` | `None` হলে default মান |
| `.map_or("", \|v\| v.trim())` | `None` হলে `""`, নাহলে trim করা মান |
| `.expect("...")` | নিশ্চিত যে এটা `Err` হবে না; হলে এই message দিয়ে panic |
| `(a).checked_div(b)` | ০ দিয়ে ভাগ হলে `None` দেয়, panic না |
| `failed.then(\|\| msg)` | `bool` → `Option`: true হলে `Some(msg)` |

`?`-এর উদাহরণ ([src/models.rs](src/models.rs)):

```rust
pub fn delete(&mut self, id: u64) -> Result<M, AppError> {
    let index = self.rows.iter()
        .position(|m| m.id() == id)
        .ok_or(AppError::NotFound(M::NAME))?;   // না পেলে এখানেই Err return
    Ok(self.rows.remove(index))
}
```

---

### ৩.১৫ Pattern matching — `match`, destructuring

**`match`** — PHP-র `match`-এর মতো, কিন্তু সব case handle না করলে compile হয় না:

```rust
let (failed, message) = match name {
    "required" => (value.is_empty(), "is required".to_string()),
    "min" => (len < num(), format!("must be at least {arg} characters")),
    other => panic!("unknown validation rule `{other}`"),   // বাকি সব
};
```

**Enum match করে ভেতরের ডেটা বের করা** ([src/views.rs](src/views.rs)):

```rust
match flash {
    Some(Flash::Success(msg)) => ...,     // msg বের হয়ে এলো
    Some(Flash::Errors(errors)) => ...,
    None => String::new(),
}
```

**Slice pattern** — list খালি কিনা:

```rust
let rows = match tasks {
    [] => "Nothing here.".to_string(),
    tasks => tasks.iter().map(|t| task_row(t)).collect(),
};
```

**Struct / tuple destructuring:**

```rust
let Task { id, title, priority, done } = task;          // সব field আলাদা variable-এ
let Task { title, .. } = ...;                           // শুধু title, বাকি বাদ
let (method, path) = (req.method().clone(), ...);       // tuple
let (name, arg) = rule.split_once(':').unwrap_or((rule, ""));   // "max:80" → ("max", "80")
for (title, priority, done) in seeds { ... }            // loop-এ tuple
```

---

### ৩.১৬ Iterator — loop ছাড়া ডেটা প্রসেস

Laravel Collection-এর `->map()->filter()` এর মতো, কিন্তু **lazy** — `collect()` না করা পর্যন্ত কিছু চলে না।

| Method | কাজ | কোথায় |
|---|---|---|
| `iter()` / `iter_mut()` / `into_iter()` | পড়া / বদলানো / মালিকানা নিয়ে ঘোরা | models.rs |
| `map` | প্রতিটাকে বদলাও | views.rs (`<option>` বানানো) |
| `filter_map` | বদলাও + `None` গুলো বাদ দাও | requests.rs |
| `flat_map` | প্রতিটা থেকে অনেকগুলো বের করে এক list | requests.rs (প্রতি field-এর সব rule) |
| `find` / `position` / `any` | খোঁজা | models.rs, requests.rs |
| `fold` | সব মিলিয়ে একটা মান বানাও | views.rs (`e()` escape) |
| `collect::<String>()` | সব টুকরো জোড়া দিয়ে একটা String | views.rs |
| `retain` / `sort_by_key` | `Vec`-কে জায়গায় বসে filter/sort | models.rs |

```rust
let errors: Vec<String> = rules.iter()
    .flat_map(|&(field, spec)| {
        let value = input.get(field).map_or("", |v| v.trim());
        spec.split('|').filter_map(move |rule| check(field, value, rule))
    })
    .collect();
```

---

### ৩.১৭ Block expression — `{ ... }` নিজেই একটা মান

Rust-এ block-এর শেষ লাইন (semicolon ছাড়া) হলো block-এর মান। এটা দিয়ে lock তাড়াতাড়ি ছেড়ে দেওয়া হয়েছে ([src/http/controllers.rs](src/http/controllers.rs)):

```rust
let message = {
    let mut db = app.db_mut();          // write lock নেওয়া হলো
    let task = db.tasks.find_or_fail(id)?;
    task.done = !task.done;
    let verb = if task.done { "Completed" } else { "Reopened" };   // if-ও একটা মান
    format!("{verb} “{}”.", task.title)  // ← block-এর মান
};                                       // ← db এখানে drop, lock ছেড়ে দেওয়া হলো
app.flash(Flash::Success(message));
```

Lock ছাড়ার জন্য আলাদা `unlock()` লাগে না — scope শেষ হলেই হয় (**RAII**)।

---

### ৩.১৮ শেয়ার করা state — `Arc`, `RwLock`, `Mutex`

সার্ভার একসাথে অনেক request সামলায় (একাধিক thread)। সবাই একই ডেটা দেখবে কিন্তু নিরাপদে:

```rust
#[derive(Clone)]
pub struct AppState {
    db: Arc<RwLock<Db>>,
    flash: Arc<Mutex<Option<Flash>>>,
}
```

| জিনিস | কাজ |
|---|---|
| `Arc<T>` | **A**tomic **R**eference **C**ount — অনেক thread একই ডেটার মালিক হতে পারে। `clone()` করলে শুধু counter বাড়ে, ডেটা কপি হয় না |
| `RwLock<T>` | একসাথে অনেকে পড়তে পারে (`read()`), অথবা একজন লিখতে পারে (`write()`) |
| `Mutex<T>` | একবারে শুধু একজন (পড়া বা লেখা যেটাই হোক) |
| `RwLockReadGuard` | lock ধরে রাখার "টিকিট" — drop হলে lock ছেড়ে দেয় |

`Option::take()` — মান বের করে নিয়ে জায়গায় `None` রেখে দেয়। তাই flash message একবার দেখানোর পর মুছে যায়:

```rust
pub fn take_flash(&self) -> Option<Flash> {
    self.flash.lock().expect("flash lock poisoned").take()
}
```

> ⚠️ **সীমাবদ্ধতা:** flash একটাই global — সব ব্যবহারকারী একই message দেখবে। আসল অ্যাপে প্রতি user-এর session লাগবে।

---

### ৩.১৯ Async — `async`, `.await`, `#[tokio::main]`

```rust
#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind(addr).await...;
    axum::serve(listener, routes::web(state)).await.unwrap();
}
```

- `async fn` একটা **Future** ফেরত দেয় — কাজটা তখনই চলে না, `.await` করলে চলে।
- `tokio` হলো runtime যেটা হাজার হাজার future একসাথে চালায়।
- `#[tokio::main]` একটা **macro** যেটা সাধারণ `main`-এর ভেতরে tokio runtime বসিয়ে দেয়।
- `async || AppError::NotFound("page")` — **async closure** (routes.rs-এর fallback)।

---

### ৩.২০ Macro — `!` চিহ্ন

যেগুলোর নামের শেষে `!` সেগুলো macro (compile-এর আগে কোড লেখে):

| Macro | কাজ |
|---|---|
| `println!("{method} {path}")` | console-এ print — `{x}` দিয়ে সরাসরি variable বসানো যায় |
| `format!(...)` | String বানায় (print করে না) |
| `write!(f, ...)` | `Display` impl-এর ভেতরে লেখা |
| `panic!(...)` | প্রোগ্রাম ক্র্যাশ — শুধু প্রোগ্রামারের ভুলের জন্য |
| `assert!` / `assert_eq!` | test-এ শর্ত যাচাই |
| `#[derive(...)]` | trait-এর কোড auto-generate (attribute macro) |

---

### ৩.২১ Raw string — `r#"..."#`

HTML-এ অনেক `"` থাকে। Raw string-এ escape করতে হয় না:

```rust
format!(r#"<div class="card"><span class="muted">{label}</span><b>{value}</b></div>"#)
```

`format!`-এ আসল `{` লিখতে হলে `{{` দিতে হয় — তাই CSS আলাদা `const STYLE`-এ রেখে `{STYLE}` দিয়ে বসানো হয়েছে।

---

### ৩.২২ Shadowing আর `mut`

- Variable ডিফল্টভাবে **বদলানো যায় না**। বদলাতে চাইলে `let mut`।
- `mut self` — method-এর ভেতরে self বদলানো যাবে (`Query::r#where` এ `self.rows.retain(..)`)।

---

## ৪. axum — Laravel-এর জায়গায় যা ব্যবহার হয়েছে

### Routing ([src/routes.rs](src/routes.rs))

```rust
Router::new()
    .route("/", get(DashboardController::index))
    .route("/tasks", post(TaskController::store))
    .route("/tasks/{id}/toggle", post(TaskController::toggle))
    .fallback(async || AppError::NotFound("page"))      // কোনো route না মিললে
    .layer(middleware::from_fn(log_requests))           // সব route-এ middleware
    .with_state(state)                                  // সবাইকে AppState দাও
```

Laravel: `Route::post('/tasks/{id}/toggle', [TaskController::class, 'toggle']);`

### Extractor — function-এর argument থেকেই request-এর ডেটা

Laravel-এ `Request $request` inject হয়। axum-এ argument-এর **type দেখে** ঠিক করে কী দেবে:

| Extractor | কী দেয় | Laravel |
|---|---|---|
| `State(app): State<AppState>` | শেয়ার করা state | `app()` container |
| `Path(id): Path<u64>` | URL-এর `{id}`, সাথে সাথে `u64`-এ রূপান্তর | route parameter `$id` |
| `Query(params): Query<HashMap<..>>` | `?filter=done` | `$request->query('filter')` |
| `Form(input): Form<HashMap<..>>` | POST ফর্মের ডেটা | `$request->input()` |

`State(app)` — এটাও pattern matching! argument-এর জায়গাতেই wrapper খুলে ভেতরের মান বের করা হয়েছে।

### Response

| Return type | ফলাফল |
|---|---|
| `Html<String>` | 200 + HTML |
| `Redirect::to("/")` | 303 redirect |
| `Result<Redirect, AppError>` | `Ok` হলে redirect, `Err` হলে `AppError`-এর 404 পেজ |

### Middleware ([src/http/middleware.rs](src/http/middleware.rs))

```rust
pub async fn log_requests(req: Request, next: Next) -> Response {
    let started = Instant::now();
    let response = next.run(req).await;    // ← Laravel-এর $next($request)
    println!("... ({:?})", started.elapsed());
    response
}
```

---

## ৫. Validation কীভাবে কাজ করে ([src/http/requests.rs](src/http/requests.rs))

1. `"required|min:3|max:80"` → `split('|')` দিয়ে প্রতিটা rule আলাদা।
2. `"max:80"` → `split_once(':')` দিয়ে `("max", "80")`।
3. ঘর খালি হলে শুধু `required` চেক হয় (Laravel-ও তাই করে)।
4. `.chars().count()` দিয়ে দৈর্ঘ্য মাপা — `.len()` byte গোনে, বাংলা অক্ষরে ভুল হতো!
5. সব error একটা `Vec<String>`-এ জমা হয় → `Err(errors)`।

---

## ৬. নিরাপত্তা — `e()` দিয়ে HTML escape

Blade-এর `{{ $title }}` নিজে থেকে escape করে। এখানে হাতে করতে হয়:

```rust
pub fn e(raw: &str) -> String {
    raw.chars().fold(String::with_capacity(raw.len()), |mut out, c| {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            ...
            _ => out.push(c),
        }
        out
    })
}
```

User যা লেখে (task title) সব `e()` দিয়ে যায়, তাই কেউ `<script>` লিখলেও সেটা শুধু লেখা হিসেবে দেখায় — চলে না (XSS থেকে সুরক্ষা)।

---

## ৭. Testing

```rust
#[cfg(test)]            // শুধু `cargo test`-এর সময় compile হয়
mod tests {
    use super::*;       // উপরের module-এর সব কিছু আনো

    #[test]
    fn store_task_rules() {
        assert!(validate(..).is_ok());
        assert_eq!(errors, ["The title field is required.", ...]);
    }
}
```

Laravel-এর PHPUnit/Pest-এর মতো, কিন্তু আলাদা package লাগে না — Rust-এ built-in।

---

## ৮. অনুশীলন (নিজে চেষ্টা করো)

সহজ থেকে কঠিন:

1. **নতুন stat card:** "Low priority" task কয়টা সেটা দেখাও। (`Stats`-এ field যোগ করো, `TaskScopes::priority` ব্যবহার করো)
2. **নতুন validation rule:** `alpha` — শুধু অক্ষর থাকতে পারবে। (`check()`-এর `match`-এ নতুন arm; `value.chars().all(..)`)
3. **নতুন filter tab:** "Low"। (`Filter` enum-এ variant যোগ করো — compiler নিজেই বলে দেবে আর কোথায় কোথায় বদলাতে হবে! এটাই Rust-এর মজা)
4. **Task edit:** `GET /tasks/{id}/edit` আর `POST /tasks/{id}` route বানাও।
5. **দ্বিতীয় model:** `Category` বানাও — `Model` trait implement করো, `Db`-তে `categories: Table<Category>` যোগ করো। দেখো `Table`-এর কোড আবার লিখতে হলো না (generic-এর শক্তি)।
6. **আসল ডেটাবেস:** `sqlx` crate দিয়ে SQLite যোগ করো, যাতে restart-এর পরেও ডেটা থাকে।

---

## ৯. শব্দকোষ

| শব্দ | সহজ মানে |
|---|---|
| Ownership | প্রতিটা মানের একজন মালিক; মালিক গেলে মানও যায় |
| Borrow (`&`) | মালিকানা না নিয়ে ধার করে ব্যবহার |
| Lifetime (`'a`) | একটা reference কতক্ষণ বৈধ |
| Trait | কী কী method থাকতে হবে তার চুক্তি (interface) |
| Generic (`<T>`) | যেকোনো type-এর জন্য একই কোড |
| Crate | Rust-এর package (Composer package-এর মতো) |
| Cargo | Rust-এর package manager + build tool (Composer + artisan) |
| Future | এমন কাজ যেটা পরে শেষ হবে (`async`) |
| Macro | কোড যেটা কোড লেখে (`!` দিয়ে চেনা যায়) |
| Panic | প্রোগ্রাম ক্র্যাশ — শুধু bug-এর জন্য, সাধারণ error-এর জন্য `Result` |
