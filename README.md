# Rustavel Dashboard

A small task dashboard written in Rust with [axum](https://github.com/tokio-rs/axum), with its files laid out like a Laravel app.
There's a Bangla walkthrough of the code in [LEARNING.md](LEARNING.md).

- Stat cards and a progress bar
- Add, complete/reopen and delete tasks
- Filter tabs (all / pending / done / high)
- Laravel-style form validation and flash messages
- Data is kept in memory, so it resets on restart

---

## Requirements

| Tool | Version | Why |
|---|---|---|
| Rust (`rustc` + `cargo`) | **1.85 or newer** | The project uses edition 2024 and async closures |
| A C linker (`cc`) | any | Rust needs one to link the final binary |
| Git | any | To clone the project (optional) |

You don't need a database, Node.js or PHP.

---

## Installation

### 1. Install system packages (the C linker)

**Ubuntu / Debian**
```bash
sudo apt update && sudo apt install -y build-essential curl git
```

**Fedora**
```bash
sudo dnf install -y gcc curl git
```

**Arch**
```bash
sudo pacman -S --needed base-devel curl git
```

**macOS**
```bash
xcode-select --install
```

**Windows:** install the [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and tick **"Desktop development with C++"**.

### 2. Install Rust

**Linux / macOS**
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
```bash
source "$HOME/.cargo/env"
```

**Windows:** download and run `rustup-init.exe` from <https://rustup.rs>.

Check that it worked, and that `rustc` is 1.85 or newer:
```bash
rustc --version && cargo --version
```

If you already had Rust installed, update it:
```bash
rustup update stable
```

### 3. Get the project

```bash
git clone <your-repo-url> rust-test && cd rust-test
```

### 4. Run it

```bash
cargo run
```

The first run downloads and compiles the crates (about a minute). Then open **http://127.0.0.1:8001**.

---

## Packages (crates)

They're listed in [Cargo.toml](Cargo.toml). `cargo` downloads them for you, so there's nothing to install by hand.

| Crate | Version | Used for |
|---|---|---|
| [`axum`](https://crates.io/crates/axum) | 0.8.9 | Web framework: routing, extractors (`State`, `Path`, `Query`, `Form`), middleware, responses |
| [`tokio`](https://crates.io/crates/tokio) | 1.54.2 (`full` feature) | Async runtime: `#[tokio::main]`, `TcpListener` |

axum pulls in a few crates of its own, such as `hyper` (HTTP server), `tower` (middleware layers), `serde` and `serde_urlencoded` (form and query-string parsing). Everything else (validation, query builder, HTML templates, escaping) is plain Rust standard library.

To add a crate later:
```bash
cargo add <crate-name>
```

---

## Commands

| Command | What it does |
|---|---|
| `cargo run` | Build and start the server on port 8001 |
| `cargo test` | Run the validation tests |
| `cargo clippy` | Lint (`rustup component add clippy` if missing) |
| `cargo fmt` | Format the code (`rustup component add rustfmt` if missing) |
| `cargo build --release` | Optimised build at `target/release/rust-test` |

---

## Routes

| Method | URL | Handler |
|---|---|---|
| GET | `/` (`?filter=all\|pending\|done\|high`) | `DashboardController::index` |
| POST | `/tasks` | `TaskController::store` |
| POST | `/tasks/{id}/toggle` | `TaskController::toggle` |
| POST | `/tasks/{id}/delete` | `TaskController::destroy` |
| any | anything else | 404 page |

---

## Project structure

```
src/
├── main.rs              # bootstrap + AppState (≈ public/index.php, service container)
├── routes.rs            # ≈ routes/web.php
├── http/
│   ├── controllers.rs   # ≈ app/Http/Controllers
│   ├── middleware.rs    # ≈ app/Http/Middleware (request logger)
│   └── requests.rs      # ≈ app/Http/Requests (validation + test)
├── models.rs            # ≈ app/Models (Eloquent-style query builder + scopes)
├── database.rs          # ≈ database/seeders
├── exceptions.rs        # ≈ app/Exceptions/Handler.php
└── views.rs             # ≈ resources/views (Blade-style HTML)
```

---

## Troubleshooting

**`cannot bind 127.0.0.1:8001: Address already in use`**: another server is already on that port. Stop it with Ctrl+C in its terminal, or find it:
```bash
ss -ltnp 'sport = :8001'
```

**`linker 'cc' not found`**: the C toolchain from step 1 is missing.

**`feature 'edition2024' is required`** or errors about `async ||`: your Rust is older than 1.85. Run `rustup update stable`.

**My tasks disappeared**: that's expected. Data lives in memory and resets every time the server restarts.
