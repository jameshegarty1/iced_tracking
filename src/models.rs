use chrono::{Datelike, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserRow {
    pub id: i64,
    pub email: String,
    pub password_hash: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub email: String,
}

#[cfg(not(target_arch = "wasm32"))]
impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        User {
            id: row.id,
            email: row.email,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionRecord {
    pub id: i64,
    pub habit_id: i64,
    pub completed_at: NaiveDateTime,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct HabitRow {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub frequency: i64,
    pub frequency_kind: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Habit {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub frequency_kind: FrequencyKind,
    pub frequency: i64,
    #[serde(default)]
    pub completions: Vec<CompletionRecord>,
}

impl Habit {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_row(row: HabitRow, completions: Vec<CompletionRecord>) -> Self {
        Habit {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            frequency: row.frequency,
            frequency_kind: FrequencyKind::from_str(&row.frequency_kind),
            completions,
        }
    }

    pub fn completions_this_period(&self, today: NaiveDate) -> i64 {
        self.completions
            .iter()
            .filter(|c| self.is_in_current_period(c.completed_at.date(), today))
            .count() as i64
    }

    fn is_in_current_period(&self, date: NaiveDate, today: NaiveDate) -> bool {
        match self.frequency_kind {
            FrequencyKind::Daily | FrequencyKind::TimesPerDay => date == today,
            FrequencyKind::Weekly | FrequencyKind::TimesPerWeek => {
                date.iso_week() == today.iso_week()
            }
            //TODO - fix the EveryNDays implementation below, 5 is made up
            FrequencyKind::EveryNDays => (today - date).num_days() < 5,
        }
    }

    pub fn is_complete(&self) -> bool {
        let today = chrono::Local::now().naive_local().date();
        self.completions_this_period(today) >= self.frequency
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewHabit {
    pub name: String,
    pub frequency: i64,
    pub frequency_kind: String,
}

#[derive(Debug, Clone, PartialEq, Copy, Serialize, Deserialize)]
pub enum FrequencyKind {
    Daily,
    Weekly,
    TimesPerDay,
    TimesPerWeek,
    EveryNDays,
}

impl Default for FrequencyKind {
    fn default() -> Self {
        FrequencyKind::Daily
    }
}

impl FrequencyKind {
    pub const ALL: [FrequencyKind; 5] = [
        FrequencyKind::Daily,
        FrequencyKind::Weekly,
        FrequencyKind::TimesPerDay,
        FrequencyKind::TimesPerWeek,
        FrequencyKind::EveryNDays,
    ];

    pub fn from_str(s: &str) -> Self {
        match s {
            "Daily" => FrequencyKind::Daily,
            "Weekly" => FrequencyKind::Weekly,
            "TimesPerDay" => FrequencyKind::TimesPerDay,
            "TimesPerWeek" => FrequencyKind::TimesPerWeek,
            "EveryNDays" => FrequencyKind::EveryNDays,
            _ => FrequencyKind::Daily,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            FrequencyKind::Daily => "Daily",
            FrequencyKind::Weekly => "Weekly",
            FrequencyKind::TimesPerDay => "TimesPerDay",
            FrequencyKind::TimesPerWeek => "TimesPerWeek",
            FrequencyKind::EveryNDays => "EveryNDays",
        }
    }
}

impl std::fmt::Display for FrequencyKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                FrequencyKind::Daily => "Daily",
                FrequencyKind::Weekly => "Weekly",
                FrequencyKind::TimesPerDay => "Times per day",
                FrequencyKind::TimesPerWeek => "Times per week",
                FrequencyKind::EveryNDays => "Every N days",
            }
        )
    }
}
