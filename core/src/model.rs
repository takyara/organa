use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Space {
    Personal,
    Work,
    School,
}

impl Space {
    pub fn code(self) -> &'static str {
        match self {
            Space::Personal => "personal",
            Space::Work => "work",
            Space::School => "school",
        }
    }
}

impl FromStr for Space {
    type Err = Error;

    fn from_str(code: &str) -> Result<Self, Self::Err> {
        match code {
            "personal" => Ok(Space::Personal),
            "work" => Ok(Space::Work),
            "school" => Ok(Space::School),
            other => Err(Error::InvalidData(format!("unknown space: {other}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Priority {
    Low,
    Normal,
    High,
}

impl Priority {
    pub fn code(self) -> i64 {
        match self {
            Priority::Low => 0,
            Priority::Normal => 1,
            Priority::High => 2,
        }
    }
}

impl TryFrom<i64> for Priority {
    type Error = Error;

    fn try_from(code: i64) -> Result<Self, Self::Error> {
        match code {
            0 => Ok(Priority::Low),
            1 => Ok(Priority::Normal),
            2 => Ok(Priority::High),
            other => Err(Error::InvalidData(format!("unknown priority: {other}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Local,
    External {
        provider: String,
        external_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub space: Space,
    pub priority: Priority,
    pub due: Option<NaiveDate>,
    pub done: bool,
    pub source: Source,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewTask {
    pub title: String,
    pub description: String,
    pub space: Space,
    pub priority: Priority,
    pub due: Option<NaiveDate>,
    pub source: Source,
}

impl NewTask {
    pub fn new(title: impl Into<String>, space: Space) -> Self {
        NewTask {
            title: title.into(),
            description: String::new(),
            space,
            priority: Priority::Normal,
            due: None,
            source: Source::Local,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    pub fn due(mut self, date: NaiveDate) -> Self {
        self.due = Some(date);
        self
    }

    pub fn source(mut self, source: Source) -> Self {
        self.source = source;
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct TaskFilter {
    pub space: Option<Space>,
    pub include_done: bool,
}
