use chrono::{Datelike, NaiveDate};
use organa_core::{Priority, Space};

pub const SPACES: [Space; 3] = [Space::Personal, Space::Work, Space::School];

pub fn space_label(space: Space) -> &'static str {
    match space {
        Space::Personal => "Personal",
        Space::Work => "Work",
        Space::School => "School",
    }
}

pub fn space_icon(space: Space) -> &'static str {
    match space {
        Space::Personal => "🏠",
        Space::Work => "💼",
        Space::School => "🎓",
    }
}

pub fn priority_label(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "Low",
        Priority::Normal => "Normal",
        Priority::High => "High",
    }
}

pub fn greeting(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DueState {
    Overdue,
    Today,
    Soon,
    Later,
}

impl DueState {
    pub fn class(self) -> &'static str {
        match self {
            DueState::Overdue => "overdue",
            DueState::Today => "today",
            DueState::Soon => "soon",
            DueState::Later => "later",
        }
    }
}

pub fn due_label(due: NaiveDate, today: NaiveDate) -> (String, DueState) {
    let days = (due - today).num_days();
    match days {
        ..0 => (
            format!("Overdue · {}", short_date(due, today)),
            DueState::Overdue,
        ),
        0 => ("Today".to_string(), DueState::Today),
        1 => ("Tomorrow".to_string(), DueState::Soon),
        2..=6 => (due.format("%A").to_string(), DueState::Soon),
        _ => (short_date(due, today), DueState::Later),
    }
}

fn short_date(date: NaiveDate, today: NaiveDate) -> String {
    if date.year() == today.year() {
        date.format("%b %-d").to_string()
    } else {
        date.format("%b %-d, %Y").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn due_labels_are_relative_to_today() {
        let today = date(2026, 12, 25);
        let cases = [
            (date(2026, 12, 20), "Overdue · Dec 20", DueState::Overdue),
            (date(2026, 12, 25), "Today", DueState::Today),
            (date(2026, 12, 26), "Tomorrow", DueState::Soon),
            (date(2026, 12, 29), "Tuesday", DueState::Soon),
            (date(2027, 1, 15), "Jan 15, 2027", DueState::Later),
        ];
        for (due, label, state) in cases {
            assert_eq!(due_label(due, today), (label.to_string(), state));
        }
    }

    #[test]
    fn greeting_follows_the_clock() {
        assert_eq!(greeting(8), "Good morning");
        assert_eq!(greeting(14), "Good afternoon");
        assert_eq!(greeting(21), "Good evening");
        assert_eq!(greeting(2), "Good evening");
    }
}
