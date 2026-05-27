use chrono::{Datelike, NaiveDate, NaiveDateTime};

#[derive(Debug, Clone)]
pub struct CompletionRecord {
    pub completed_at: NaiveDateTime,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Habit {
    pub id: i64,
    pub name: String,
    pub frequency_kind: FrequencyKind,
    pub frequency: i64,
    pub completions: Vec<CompletionRecord>,
    pub last_reset: NaiveDate,
}

#[derive(Debug, Clone)]
pub struct NewHabit {
    pub name: String,
    pub frequency: i64,
    pub frequency_kind: String,
}

#[derive(Debug, Clone, PartialEq, Copy)]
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

impl FrequencyKind {
    pub const ALL: [FrequencyKind; 5] = [
        FrequencyKind::Daily,
        FrequencyKind::Weekly,
        FrequencyKind::TimesPerDay,
        FrequencyKind::TimesPerWeek,
        FrequencyKind::EveryNDays,
    ];
}

impl Habit {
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
            //TODO - fix the EveryNDays implementation below , 5 is made up
            FrequencyKind::EveryNDays => (today - date).num_days() < 5 as i64,
        }
    }

    pub fn is_complete(&self) -> bool {
        let today = chrono::Local::now().naive_local().date();
        self.completions_this_period(today) >= self.frequency
    }

    pub fn complete(&mut self) {
        self.completions.push(CompletionRecord {
            completed_at: chrono::Local::now().naive_local(),
        });
    }
}
