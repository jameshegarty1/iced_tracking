use crate::models::{FrequencyKind, Habit, NewHabit};
use chrono::NaiveDate;

#[derive(Debug, Clone)]
pub enum Message {
    UsernameChanged(String),
    PasswordChanged(String),
    LoginPressed,

    Complete(usize),
    Logout,
    ResetPeriods(NaiveDate),

    ExpandToggled(bool),
    FrequencySelected(FrequencyKind),
    FrequencyChanged(u8),
    FrequencySubmitted,
    NameChanged(String),
    SubmitPressed,
    NewHabit(NewHabit),
    HabitCreated(Habit),
    Closed,
}
