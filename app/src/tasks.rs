use chrono::{Local, NaiveDate};
use dioxus::prelude::*;
use organa_core::{NewTask, Priority, Space, Task, TaskFilter};
use uuid::Uuid;

use crate::Db;

const SPACES: [Space; 3] = [Space::Personal, Space::Work, Space::School];

fn space_label(space: Space) -> &'static str {
    match space {
        Space::Personal => "Personal",
        Space::Work => "Work",
        Space::School => "School",
    }
}

fn parse_priority(code: &str) -> Priority {
    match code {
        "0" => Priority::Low,
        "2" => Priority::High,
        _ => Priority::Normal,
    }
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
    let mut space = use_signal(|| None::<Space>);
    let mut show_done = use_signal(|| false);
    let revision = use_signal(|| 0u32);
    let error = use_signal(|| None::<String>);

    let tasks = use_memo({
        let db = db.clone();
        move || {
            revision.read();
            let filter = TaskFilter {
                space: space(),
                include_done: show_done(),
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
    let delete = use_callback({
        let db = db.clone();
        move |id: Uuid| apply(revision, error, db.delete_task(id))
    });

    rsx! {
        div { class: "layout",
            nav { class: "sidebar",
                h1 { class: "brand", "Organa" }
                SpaceButton {
                    label: "All",
                    active: space().is_none(),
                    onclick: move |_| space.set(None),
                }
                for s in SPACES {
                    SpaceButton {
                        key: "{s.code()}",
                        label: space_label(s),
                        active: space() == Some(s),
                        onclick: move |_| space.set(Some(s)),
                    }
                }
            }
            main { class: "content",
                header { class: "content-header",
                    h2 { {space().map_or("All tasks", space_label)} }
                    label { class: "toggle",
                        input {
                            r#type: "checkbox",
                            checked: show_done(),
                            onchange: move |e| show_done.set(e.checked()),
                        }
                        "Show completed"
                    }
                }
                if let Some(message) = error() {
                    div { class: "error", "{message}" }
                }
                NewTaskForm { space: space().unwrap_or(Space::Personal), on_create: create }
                match tasks() {
                    Ok(list) if list.is_empty() => rsx! {
                        p { class: "empty", "Nothing to do here." }
                    },
                    Ok(list) => rsx! {
                        ul { class: "task-list",
                            for task in list {
                                TaskRow {
                                    key: "{task.id}",
                                    task,
                                    show_space: space().is_none(),
                                    on_toggle: toggle,
                                    on_delete: delete,
                                }
                            }
                        }
                    },
                    Err(e) => rsx! {
                        div { class: "error", "{e}" }
                    },
                }
            }
        }
    }
}

#[component]
fn SpaceButton(label: &'static str, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    rsx! {
        button {
            class: if active { "space-button active" } else { "space-button" },
            onclick: move |e| onclick.call(e),
            "{label}"
        }
    }
}

#[component]
fn NewTaskForm(space: Space, on_create: EventHandler<NewTask>) -> Element {
    let mut title = use_signal(String::new);
    let mut due = use_signal(String::new);
    let mut priority = use_signal(|| Priority::Normal);

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let text = title().trim().to_string();
        if text.is_empty() {
            return;
        }
        let mut new = NewTask::new(text, space).priority(priority());
        if let Ok(date) = NaiveDate::parse_from_str(&due(), "%Y-%m-%d") {
            new = new.due(date);
        }
        on_create.call(new);
        title.set(String::new());
        due.set(String::new());
        priority.set(Priority::Normal);
    };

    rsx! {
        form { class: "new-task", onsubmit: submit,
            input {
                class: "new-task-title",
                placeholder: "Add a task to {space_label(space)}…",
                value: "{title}",
                oninput: move |e| title.set(e.value()),
            }
            input {
                r#type: "date",
                value: "{due}",
                oninput: move |e| due.set(e.value()),
            }
            select { onchange: move |e| priority.set(parse_priority(&e.value())),
                option { value: "0", selected: priority() == Priority::Low, "Low" }
                option { value: "1", selected: priority() == Priority::Normal, "Normal" }
                option { value: "2", selected: priority() == Priority::High, "High" }
            }
            button { r#type: "submit", "Add" }
        }
    }
}

#[component]
fn TaskRow(
    task: Task,
    show_space: bool,
    on_toggle: EventHandler<Uuid>,
    on_delete: EventHandler<Uuid>,
) -> Element {
    let id = task.id;
    let overdue = !task.done && task.due.is_some_and(|d| d < Local::now().date_naive());

    rsx! {
        li { class: if task.done { "task done" } else { "task" },
            input {
                r#type: "checkbox",
                checked: task.done,
                onchange: move |_| on_toggle.call(id),
            }
            div { class: "task-body",
                span { class: "task-title", "{task.title}" }
                div { class: "task-meta",
                    if show_space {
                        span { class: "tag", {space_label(task.space)} }
                    }
                    if let Some(date) = task.due {
                        span { class: if overdue { "due overdue" } else { "due" },
                            {date.format("%b %-d").to_string()}
                        }
                    }
                }
            }
            if task.priority == Priority::High {
                span { class: "badge", "High" }
            }
            button {
                class: "icon-button",
                title: "Delete",
                onclick: move |_| on_delete.call(id),
                "✕"
            }
        }
    }
}
