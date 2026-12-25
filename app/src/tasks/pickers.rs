use dioxus::prelude::*;
use organa_core::{Priority, Space};

use crate::display::{SPACES, priority_label, space_icon, space_label};

#[component]
pub fn SpacePicker(value: Space, on_change: EventHandler<Space>) -> Element {
    rsx! {
        div { class: "chips",
            for space in SPACES {
                button {
                    key: "{space.code()}",
                    r#type: "button",
                    class: if space == value { "chip {space.code()} selected" } else { "chip {space.code()}" },
                    onclick: move |_| on_change.call(space),
                    "{space_icon(space)} {space_label(space)}"
                }
            }
        }
    }
}

#[component]
pub fn PriorityPicker(value: Priority, on_change: EventHandler<Priority>) -> Element {
    rsx! {
        div { class: "chips",
            for priority in [Priority::Low, Priority::Normal, Priority::High] {
                button {
                    key: "{priority.code()}",
                    r#type: "button",
                    class: if priority == value { "chip priority-{priority.code()} selected" } else { "chip priority-{priority.code()}" },
                    onclick: move |_| on_change.call(priority),
                    {priority_label(priority)}
                }
            }
        }
    }
}

#[component]
pub fn DateInput(value: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        div { class: "date-input",
            input {
                r#type: "date",
                value: "{value}",
                oninput: move |e| on_change.call(e.value()),
            }
            if !value.is_empty() {
                button {
                    r#type: "button",
                    class: "date-clear",
                    title: "Clear date",
                    onclick: move |_| on_change.call(String::new()),
                    "✕"
                }
            }
        }
    }
}
