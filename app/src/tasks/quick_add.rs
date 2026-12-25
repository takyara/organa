use chrono::{NaiveDate, TimeDelta};
use dioxus::prelude::*;
use organa_core::{NewTask, Priority, Space};

use super::pickers::{DateInput, PriorityPicker, SpacePicker};
use crate::display::space_label;

#[component]
pub fn QuickAdd(
    fixed_space: Option<Space>,
    today: NaiveDate,
    on_create: EventHandler<NewTask>,
) -> Element {
    let mut title = use_signal(String::new);
    let mut due = use_signal(String::new);
    let mut priority = use_signal(|| Priority::Normal);
    let mut chosen_space = use_signal(|| Space::Personal);
    let space = fixed_space.unwrap_or(chosen_space());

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

    let mut quick_date = move |offset: i64| {
        let date = today + TimeDelta::days(offset);
        due.set(date.format("%Y-%m-%d").to_string());
    };

    rsx! {
        form { class: "quick-add {space.code()}", onsubmit: submit,
            div { class: "quick-add-row",
                span { class: "quick-add-plus", "+" }
                input {
                    class: "quick-add-title",
                    placeholder: "Add a task to {space_label(space)}…",
                    value: "{title}",
                    oninput: move |e| title.set(e.value()),
                }
                button { class: "primary", r#type: "submit", disabled: title().trim().is_empty(), "Add" }
            }
            if !title().is_empty() {
                div { class: "quick-add-options",
                    if fixed_space.is_none() {
                        SpacePicker { value: space, on_change: move |s| chosen_space.set(s) }
                    }
                    div { class: "chips",
                        button { r#type: "button", class: "chip", onclick: move |_| quick_date(0), "Today" }
                        button { r#type: "button", class: "chip", onclick: move |_| quick_date(1), "Tomorrow" }
                    }
                    DateInput { value: due(), on_change: move |v| due.set(v) }
                    PriorityPicker { value: priority(), on_change: move |p| priority.set(p) }
                }
            }
        }
    }
}
