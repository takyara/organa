use chrono::NaiveDate;
use dioxus::prelude::*;
use organa_core::{Priority, Task};
use uuid::Uuid;

use super::pickers::{DateInput, PriorityPicker, SpacePicker};
use crate::display::{due_label, space_icon, space_label};

#[component]
pub fn TaskCard(
    task: Task,
    editing: bool,
    show_space: bool,
    today: NaiveDate,
    on_toggle: EventHandler<Uuid>,
    on_edit: EventHandler<Uuid>,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Task>,
    on_delete: EventHandler<Uuid>,
) -> Element {
    if editing {
        return rsx! {
            TaskEditor { task, on_cancel, on_save, on_delete }
        };
    }

    let id = task.id;
    let due = task.due.map(|date| due_label(date, today));
    let done_class = if task.done { "done" } else { "" };

    rsx! {
        li { class: "task {task.space.code()} {done_class}",
            button {
                class: "check",
                title: if task.done { "Mark as not done" } else { "Mark as done" },
                onclick: move |_| on_toggle.call(id),
                if task.done { "✓" }
            }
            div { class: "task-main", onclick: move |_| on_edit.call(id),
                span { class: "task-title", "{task.title}" }
                if !task.description.is_empty() {
                    span { class: "task-description", "{task.description}" }
                }
                div { class: "task-meta",
                    if show_space {
                        span { class: "pill {task.space.code()}",
                            "{space_icon(task.space)} {space_label(task.space)}"
                        }
                    }
                    if let Some((label, state)) = due {
                        span { class: "pill due {state.class()}", "📅 {label}" }
                    }
                    if task.priority == Priority::High {
                        span { class: "pill high", "🔥 High" }
                    }
                }
            }
        }
    }
}

#[component]
fn TaskEditor(
    task: Task,
    on_cancel: EventHandler<()>,
    on_save: EventHandler<Task>,
    on_delete: EventHandler<Uuid>,
) -> Element {
    let mut title = use_signal(|| task.title.clone());
    let mut description = use_signal(|| task.description.clone());
    let mut due = use_signal(|| {
        task.due
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    });
    let mut priority = use_signal(|| task.priority);
    let mut space = use_signal(|| task.space);
    let id = task.id;

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let text = title().trim().to_string();
        if text.is_empty() {
            return;
        }
        let mut updated = task.clone();
        updated.title = text;
        updated.description = description().trim().to_string();
        updated.due = NaiveDate::parse_from_str(&due(), "%Y-%m-%d").ok();
        updated.priority = priority();
        updated.space = space();
        on_save.call(updated);
    };

    rsx! {
        li { class: "task editing {space().code()}",
            form { class: "editor", onsubmit: submit,
                input {
                    class: "editor-title",
                    value: "{title}",
                    placeholder: "Task title",
                    autofocus: true,
                    oninput: move |e| title.set(e.value()),
                }
                textarea {
                    class: "editor-description",
                    value: "{description}",
                    placeholder: "Notes",
                    rows: 3,
                    oninput: move |e| description.set(e.value()),
                }
                div { class: "editor-fields",
                    label { "Space" }
                    SpacePicker { value: space(), on_change: move |s| space.set(s) }
                    label { "Due" }
                    DateInput { value: due(), on_change: move |v| due.set(v) }
                    label { "Priority" }
                    PriorityPicker { value: priority(), on_change: move |p| priority.set(p) }
                }
                div { class: "editor-actions",
                    button {
                        r#type: "button",
                        class: "danger",
                        onclick: move |_| on_delete.call(id),
                        "Delete"
                    }
                    span { class: "spacer" }
                    button { r#type: "button", class: "ghost", onclick: move |_| on_cancel.call(()), "Cancel" }
                    button { r#type: "submit", class: "primary", "Save" }
                }
            }
        }
    }
}
