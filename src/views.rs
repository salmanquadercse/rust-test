//! resources/views — Blade-ish: a layout, a few components, and `e()` for escaping.

use axum::{http::StatusCode, response::Html};

use crate::{
    APP_NAME, Flash,
    http::controllers::{Filter, Stats},
    models::{Priority, Task},
};

/// Blade's `{{ $value }}`: escape anything a user typed.
pub fn e(raw: &str) -> String {
    raw.chars().fold(String::with_capacity(raw.len()), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
        out
    })
}

const STYLE: &str = r#"
:root{--bg:#0f172a;--card:#1e293b;--line:#334155;--text:#e2e8f0;--muted:#94a3b8;--accent:#f97316}
*{box-sizing:border-box}
body{margin:0;font:15px/1.5 system-ui,sans-serif;background:var(--bg);color:var(--text)}
main{max-width:960px;margin:0 auto;padding:32px 20px}
header{display:flex;justify-content:space-between;align-items:baseline;margin-bottom:24px}
h1{margin:0;font-size:24px}
h2{font-size:16px;margin:0 0 12px}
.muted{color:var(--muted)}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:16px;margin-bottom:16px}
.card{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:16px;margin-bottom:16px}
.cards .card{margin:0}
.card b{display:block;font-size:28px}
progress{width:100%;height:10px;accent-color:var(--accent)}
.row{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
input,select,button{font:inherit;padding:8px 12px;border-radius:8px;border:1px solid var(--line);background:var(--bg);color:var(--text)}
input{flex:1;min-width:200px}
button{cursor:pointer;background:var(--accent);border-color:var(--accent);color:#111;font-weight:600}
button.ghost{background:transparent;color:var(--text);border-color:var(--line);font-weight:400}
form.inline{display:inline}
.tabs{margin-bottom:8px}
.tabs a{color:var(--muted);text-decoration:none;padding:6px 12px;border-radius:999px}
.tabs a.active{background:var(--bg);color:var(--text)}
table{width:100%;border-collapse:collapse}
td,th{padding:10px;border-bottom:1px solid var(--line);text-align:left}
td:last-child{text-align:right;white-space:nowrap}
.done{text-decoration:line-through;color:var(--muted)}
.badge{padding:2px 10px;border-radius:999px;font-size:12px;font-weight:600;color:#111}
.flash{padding:12px 16px;border-radius:8px;margin-bottom:16px}
.flash.ok{background:#14532d}.flash.err{background:#7f1d1d}
.flash ul{margin:0;padding-left:18px}
"#;

fn layout(title: &str, content: &str) -> Html<String> {
    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · {APP_NAME}</title>
<style>{STYLE}</style>
</head>
<body><main>{content}</main></body>
</html>"#,
        title = e(title),
    ))
}

// ---------------------------------------------------------------- components

fn stat_card(label: &str, value: impl std::fmt::Display) -> String {
    format!(r#"<div class="card"><span class="muted">{label}</span><b>{value}</b></div>"#)
}

fn badge(priority: Priority) -> String {
    format!(r#"<span class="badge" style="background:{}">{priority}</span>"#, priority.color())
}

fn flash_message(flash: Option<Flash>) -> String {
    match flash {
        Some(Flash::Success(msg)) => format!(r#"<div class="flash ok" role="status">{}</div>"#, e(&msg)),
        Some(Flash::Errors(errors)) => {
            let items: String = errors.iter().map(|err| format!("<li>{}</li>", e(err))).collect();
            format!(r#"<div class="flash err" role="alert"><ul>{items}</ul></div>"#)
        }
        None => String::new(),
    }
}

fn task_row(task: &Task) -> String {
    let Task { id, title, priority, done } = task;
    let (class, action) = if *done { ("done", "Reopen") } else { ("", "Complete") };
    format!(
        r#"<tr>
<td class="{class}">{title}</td>
<td>{badge}</td>
<td>
  <form class="inline" method="post" action="/tasks/{id}/toggle"><button class="ghost">{action}</button></form>
  <form class="inline" method="post" action="/tasks/{id}/delete"><button class="ghost">Delete</button></form>
</td>
</tr>"#,
        title = e(title),
        badge = badge(*priority),
    )
}

// ---------------------------------------------------------------- pages

pub fn dashboard(stats: &Stats, tasks: &[&Task], active: Filter, flash: Option<Flash>) -> Html<String> {
    let options: String = Priority::ALL
        .iter()
        .map(|p| {
            let selected = if *p == Priority::Medium { " selected" } else { "" };
            format!(r#"<option value="{p}"{selected}>{p}</option>"#)
        })
        .collect();

    let tabs: String = Filter::ALL
        .iter()
        .map(|&f| {
            let class = if f == active { "active" } else { "" };
            format!(r#"<a class="{class}" href="/?filter={0}">{0}</a>"#, f.slug())
        })
        .collect();

    let rows = match tasks {
        [] => r#"<tr><td colspan="3" class="muted">Nothing here.</td></tr>"#.to_string(),
        tasks => tasks.iter().map(|t| task_row(t)).collect(),
    };

    let content = format!(
        r#"<header><h1>{APP_NAME}</h1><span class="muted">{percent}% complete</span></header>
{flash}
<section class="cards">
  {total}{done}{pending}{high}
</section>
<progress value="{percent}" max="100" aria-label="Tasks complete">{percent}%</progress>

<section class="card" style="margin-top:16px">
  <h2>New task</h2>
  <form method="post" action="/tasks" class="row">
    <label for="title" class="muted">Title</label>
    <input id="title" name="title" maxlength="80" placeholder="What needs doing?">
    <label for="priority" class="muted">Priority</label>
    <select id="priority" name="priority">{options}</select>
    <button>Add task</button>
  </form>
</section>

<section class="card">
  <nav class="tabs row" aria-label="Filter tasks">{tabs}</nav>
  <table>
    <thead><tr><th>Task</th><th>Priority</th><th></th></tr></thead>
    <tbody>{rows}</tbody>
  </table>
</section>"#,
        flash = flash_message(flash),
        percent = stats.percent_done(),
        total = stat_card("Total tasks", stats.total),
        done = stat_card("Completed", stats.done),
        pending = stat_card("Pending", stats.pending()),
        high = stat_card("High priority open", stats.high_open),
    );

    layout("Dashboard", &content)
}

pub fn error_page(status: StatusCode, message: &str) -> Html<String> {
    let code = status.as_u16();
    let content = format!(
        r#"<section class="card"><h1>{code}</h1><p>{}</p><a href="/" style="color:var(--accent)">Back to dashboard</a></section>"#,
        e(message),
    );
    layout(&code.to_string(), &content)
}
