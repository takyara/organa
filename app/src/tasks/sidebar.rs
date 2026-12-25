use dioxus::prelude::*;

use super::{SpaceStats, View};
use crate::display::{space_icon, space_label};

#[component]
pub fn Sidebar(
    current: View,
    today_count: usize,
    all_count: usize,
    stats: Vec<SpaceStats>,
    on_select: EventHandler<View>,
) -> Element {
    rsx! {
        nav { class: "sidebar",
            div { class: "brand",
                span { class: "brand-logo", "O" }
                span { "Organa" }
            }
            NavItem { view: View::Today, current, icon: "☀️", label: "Today", count: today_count, on_select }
            NavItem { view: View::All, current, icon: "📋", label: "All tasks", count: all_count, on_select }
            p { class: "nav-heading", "Spaces" }
            for stat in stats {
                NavItem {
                    key: "{stat.space.code()}",
                    view: View::Space(stat.space),
                    current,
                    icon: space_icon(stat.space),
                    label: space_label(stat.space),
                    count: stat.open,
                    on_select,
                }
            }
        }
    }
}

#[component]
fn NavItem(
    view: View,
    current: View,
    icon: &'static str,
    label: &'static str,
    count: usize,
    on_select: EventHandler<View>,
) -> Element {
    let space_class = match view {
        View::Space(space) => space.code(),
        _ => "neutral",
    };
    let active = if view == current { "active" } else { "" };

    rsx! {
        button {
            class: "nav-item {space_class} {active}",
            onclick: move |_| on_select.call(view),
            span { class: "nav-icon", "{icon}" }
            span { class: "nav-label", "{label}" }
            if count > 0 {
                span { class: "nav-count", "{count}" }
            }
        }
    }
}
