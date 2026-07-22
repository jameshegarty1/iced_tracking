use crate::api::AuthResponse;
use iced_habits::models::{FrequencyKind, Habit, NewHabit};

#[derive(Debug, Clone)]
pub enum Message {
    // Login screen
    UsernameChanged(String),
    PasswordChanged(String),
    ConfPasswordChanged(String),
    LoginModeToggled(bool),
    LoginPressed,
    SignupPressed,
    LoginResult(Result<AuthResponse, String>),
    SignupResult(Result<AuthResponse, String>),

    // Habits screen
    Complete(usize),
    HabitCompleted(Result<Habit, String>),
    Logout,
    HabitsLoaded(Result<Vec<Habit>, String>),

    // Habit form
    ExpandToggled(bool),
    FrequencySelected(FrequencyKind),
    FrequencyChanged(u8),
    FrequencySubmitted,
    NameChanged(String),
    NewHabit(NewHabit),
    HabitCreated(Result<Habit, String>),
    Closed,
}
