mod pickers;
mod quick_add;
mod sidebar;
mod task_card;

use chrono::{Local, NaiveDate, Timelike};
use dioxus::prelude::*;
use organa_core::{NewTask, Space, Task, TaskFilter};
use uuid::Uuid;

use crate::Db;
use crate::display::{SPACES, greeting, space_icon, space_label};
use quick_add::QuickAdd;
use sidebar::Sidebar;
use task_card::TaskCard;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Today,
    All,
    Space(Space),
}

impl View {
    fn matches(self, task: &Task, today: NaiveDate) -> bool {
        match self {
            View::Today => task.due.is_some_and(|due| due <= today),
            View::All => true,
            View::Space(space) => task.space == space,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceStats {
    pub space: Space,
    pub open: usize,
    pub done: usize,
}

fn apply<T>(
    mut revision: Signal<u32>,
    mut error: Signal<Option<String>>,
    result: organa_core::Result<T>,
) {
    match result {
        Ok(_) => {
            error.set(None);
            revision += 1;
        }
        Err(e) => error.set(Some(e.to_string())),
    }
}

#[component]
pub fn TasksPage() -> Element {
    let db = use_context::<Db>();
    let mut view = use_signal(|| View::Today);
    let mut editing = use_signal(|| None::<Uuid>);
    let mut show_completed = use_signal(|| false);
    let revision = use_signal(|| 0u32);
    let mut error = use_signal(|| None::<String>);

    let all_tasks = use_memo({
        let db = db.clone();
        move || {
            revision.read();
            let filter = TaskFilter {
                space: None,
                include_done: true,
            };
            db.list_tasks(&filter).map_err(|e| e.to_string())
        }
    });

    let create = use_callback({
        let db = db.clone();
        move |new: NewTask| apply(revision, error, db.create_task(new))
    });
    let toggle = use_callback({
        let db = db.clone();
        move |id: Uuid| apply(revision, error, db.toggle_task(id))
    });
    let save = use_callback({
        let db = db.clone();
        move |mut task: Task| {
            apply(revision, error, db.update_task(&mut task));
            editing.set(None);
        }
    });
    let delete = use_callback({
        let db = db.clone();
        move |id: Uuid| {
            apply(revision, error, db.delete_task(id));
            editing.set(None);
        }
    });
    let select_view = use_callback(move |next: View| {
        view.set(next);
        editing.set(None);
    });

    let tasks = match all_tasks() {
        Ok(tasks) => tasks,
        Err(e) => return rsx! { div { class: "banner error", "{e}" } },
    };

    let now = Local::now();
    let today = now.date_naive();
    let current = view();
    let open_count = |v: View| {
        tasks
            .iter()
            .filter(|t| !t.done && v.matches(t, today))
            .count()
    };
    let stats: Vec<SpaceStats> = SPACES
        .iter()
        .map(|&space| SpaceStats {
            space,
            open: tasks.iter().filter(|t| t.space == space && !t.done).count(),
            done: tasks.iter().filter(|t| t.space == space && t.done).count(),
        })
        .collect();
    let (open, completed): (Vec<Task>, Vec<Task>) = tasks
        .iter()
        .filter(|t| current.matches(t, today))
        .cloned()
        .partition(|t| !t.done);

    let (title, subtitle) = match current {
        View::Today => (
            greeting(now.hour()).to_string(),
            format!(
                "{} · {}",
                now.format("%A, %B %-d"),
                plural(open.len(), "task", "for today")
            ),
        ),
        View::All => (
            "All tasks".to_string(),
            plural(open.len(), "open task", "across your spaces"),
        ),
        View::Space(space) => (
            format!("{} {}", space_icon(space), space_label(space)),
            format!("{} open · {} done", open.len(), completed.len()),
        ),
    };
    let fixed_space = match current {
        View::Space(space) => Some(space),
        _ => None,
    };

    rsx! {
        div { class: "layout",
            Sidebar {
                current,
                today_count: open_count(View::Today),
                all_count: open_count(View::All),
                stats: stats.clone(),
                on_select: select_view,
            }
            main { class: "content",
                header { class: "hero",
                    h1 { "{title}" }
                    p { "{subtitle}" }
                }
                if fixed_space.is_none() {
                    div { class: "space-cards",
                        for stat in stats {
                            SpaceCard { key: "{stat.space.code()}", stat, on_select: select_view }
                        }
                    }
                }
                if let Some(message) = error() {
                    div { class: "banner error",
                        span { "{message}" }
                        button { class: "banner-close", onclick: move |_| error.set(None), "✕" }
                    }
                }
                QuickAdd { fixed_space, today, on_create: create }
                if open.is_empty() {
                    EmptyState { view: current }
                } else {
                    ul { class: "task-list",
                        for task in open {
                            TaskCard {
                                key: "{task.id}",
                                editing: editing() == Some(task.id),
                                show_space: fixed_space.is_none(),
                                today,
                                task,
                                on_toggle: toggle,
                                on_edit: move |id| editing.set(Some(id)),
                                on_cancel: move |_| editing.set(None),
                                on_save: save,
                                on_delete: delete,
                            }
                        }
                    }
                }
                if !completed.is_empty() {
                    button {
                        class: "completed-toggle",
                        onclick: move |_| show_completed.toggle(),
                        span { class: if show_completed() { "chevron open" } else { "chevron" }, "›" }
                        "Completed ({completed.len()})"
                    }
                    if show_completed() {
                        ul { class: "task-list completed",
                            for task in completed {
                                TaskCard {
                                    key: "{task.id}",
                                    editing: editing() == Some(task.id),
                                    show_space: fixed_space.is_none(),
                                    today,
                                    task,
                                    on_toggle: toggle,
                                    on_edit: move |id| editing.set(Some(id)),
                                    on_cancel: move |_| editing.set(None),
                                    on_save: save,
                                    on_delete: delete,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn plural(count: usize, noun: &str, suffix: &str) -> String {
    match count {
        0 => format!("No {noun}s {suffix}"),
        1 => format!("1 {noun} {suffix}"),
        n => format!("{n} {noun}s {suffix}"),
    }
}

#[component]
fn SpaceCard(stat: SpaceStats, on_select: EventHandler<View>) -> Element {
    let total = stat.open + stat.done;
    let progress = (stat.done * 100).checked_div(total).unwrap_or(0);

    rsx! {
        button {
            class: "space-card {stat.space.code()}",
            onclick: move |_| on_select.call(View::Space(stat.space)),
            span { class: "space-card-icon", {space_icon(stat.space)} }
            span { class: "space-card-name", {space_label(stat.space)} }
            span { class: "space-card-count", "{stat.open}" }
            span { class: "space-card-caption", if stat.open == 1 { "task left" } else { "tasks left" } }
            div { class: "progress",
                div { class: "progress-fill", style: "width: {progress}%" }
            }
        }
    }
}

#[component]
fn EmptyState(view: View) -> Element {
    let (icon, text) = match view {
        View::Today => ("☀️", "Nothing due today. Enjoy your day!"),
        View::All => ("🌱", "No tasks yet. Add your first one above."),
        View::Space(_) => ("✨", "All clear in this space."),
    };

    rsx! {
        div { class: "empty",
            span { class: "empty-icon", "{icon}" }
            p { "{text}" }
        }
    }
}
