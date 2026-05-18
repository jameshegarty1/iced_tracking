use chrono::{Datelike, NaiveDate, NaiveDateTime};
use iced::Alignment::Start;
use iced::Theme;
use iced::widget::{button, column, combo_box, container, row, space, text, text_input, toggler};
use iced::{Center, Element, Fill};

// Model
//

#[derive(Debug, Clone)]
pub struct CompletionRecord {
    pub completed_at: NaiveDateTime,
}

#[derive(Default)]
struct Habit {
    name: String,
    frequency: Frequency,
    completions: Vec<CompletionRecord>,
    last_reset: NaiveDate,
}

#[derive(Debug, Clone, Default)]
pub enum Frequency {
    #[default]
    Daily,
    Weekly,
    TimesPerDay(u32),
    TimesPerWeek(u32),
    EveryNDays(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FrequencyKind {
    Daily,
    Weekly,
    TimesPerDay,
    TimesPerWeek,
    EveryNDays,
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

    // Convert to real Frequency once user also provides the number
    pub fn to_frequency(&self, n: u32) -> Frequency {
        match self {
            FrequencyKind::Daily => Frequency::Daily,
            FrequencyKind::Weekly => Frequency::Weekly,
            FrequencyKind::TimesPerDay => Frequency::TimesPerDay(n),
            FrequencyKind::TimesPerWeek => Frequency::TimesPerWeek(n),
            FrequencyKind::EveryNDays => Frequency::EveryNDays(n),
        }
    }
}

impl Habit {
    fn target(&self) -> u32 {
        match self.frequency {
            Frequency::Daily => 1,
            Frequency::Weekly => 1,
            Frequency::TimesPerDay(n) => n,
            Frequency::TimesPerWeek(n) => n,
            Frequency::EveryNDays(_) => 1,
        }
    }
    fn completions_this_period(&self, today: NaiveDate) -> u32 {
        self.completions
            .iter()
            .filter(|c| self.is_in_current_period(c.completed_at.date(), today))
            .count() as u32
    }

    fn is_in_current_period(&self, date: NaiveDate, today: NaiveDate) -> bool {
        match self.frequency {
            Frequency::Daily | Frequency::TimesPerDay(_) => date == today,
            Frequency::Weekly | Frequency::TimesPerWeek(_) => date.iso_week() == today.iso_week(),
            Frequency::EveryNDays(n) => (today - date).num_days() < n as i64,
        }
    }

    fn is_complete(&self) -> bool {
        let today = chrono::Local::now().naive_local().date();
        self.completions_this_period(today) >= self.target()
    }

    fn complete(&mut self) {
        self.completions.push(CompletionRecord {
            completed_at: chrono::Local::now().naive_local(),
        });
    }
}
// --- Messages ---

#[derive(Debug, Clone)]
enum Message {
    // Login screen messages
    UsernameChanged(String),
    PasswordChanged(String),
    LoginPressed,

    // Habits screen messages
    Complete(usize),
    Logout,
    ResetPeriods(chrono::NaiveDate),

    // Forms
    ExpandToggled(bool),
    FrequencySelected(FrequencyKind),
    Closed,
}

// --- Screens ---

#[derive(Default)]
struct LoginScreen {
    username: String,
    password: String,
    error: Option<String>,
}

#[derive(Default)]
struct HabitForm {
    expanded: bool,
    frequency_kind: Option<FrequencyKind>,
    name: String,
}

struct HabitsScreen {
    username: String,
    habits: Vec<Habit>,
    frequencies: combo_box::State<FrequencyKind>,
    habit_form: HabitForm,
}

// --- Root app state ---

enum App {
    Login(LoginScreen),
    Habits(HabitsScreen),
}

impl Default for App {
    fn default() -> Self {
        //App::Login(LoginScreen::default())
        App::Habits(HabitsScreen {
            username: String::from("admin"),

            habits: vec![
                Habit {
                    name: String::from("Exercise"),
                    ..Default::default()
                },
                Habit {
                    name: String::from("Read"),
                    ..Default::default()
                },
            ],

            frequencies: combo_box::State::new(FrequencyKind::ALL.to_vec()),
            habit_form: HabitForm::default(),
        })
    }
}

// --- Update & View on root ---

impl App {
    fn update(&mut self, message: Message) {
        match self {
            App::Login(screen) => match message {
                Message::UsernameChanged(v) => screen.username = v,
                Message::PasswordChanged(v) => screen.password = v,
                Message::LoginPressed => {
                    // Replace with real auth later
                    if screen.username == "admin" && screen.password == "pass" {
                        *self = App::Habits(HabitsScreen {
                            username: screen.username.clone(),
                            habits: vec![
                                Habit {
                                    name: String::from("Exercise"),
                                    ..Default::default()
                                },
                                Habit {
                                    name: String::from("Read"),
                                    ..Default::default()
                                },
                            ],
                            frequencies: combo_box::State::new(FrequencyKind::ALL.to_vec()),
                            habit_form: HabitForm::default(),
                        });
                    } else {
                        screen.error = Some(String::from("Invalid credentials"));
                    }
                }
                _ => {}
            },

            App::Habits(screen) => match message {
                Message::Complete(i) => {
                    if let Some(habit) = screen.habits.get_mut(i) {
                        habit.complete();
                    }
                }
                Message::Logout => {
                    *self = App::Login(LoginScreen::default());
                }

                Message::ResetPeriods(today) => {
                    for habit in &mut screen.habits {
                        todo!();
                    }
                }
                Message::FrequencySelected(freq) => screen.habit_form.frequency_kind = Some(freq),
                Message::ExpandToggled(is_expanded) => screen.habit_form.expanded = is_expanded,
                Message::Closed => {}
                Message::Logout => {}
                _ => {}
            },
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match self {
            App::Login(screen) => LoginScreen::view(screen),
            App::Habits(screen) => HabitsScreen::view(screen),
        }
    }
}

// Components

fn header(username: &str) -> Element<'_, Message> {
    row![
        text(format!("Welcome, {}", username)).size(24),
        space().width(Fill),
        button("Logout").on_press(Message::Logout),
    ]
    .align_y(Center)
    .width(Fill)
    .into()
}

fn habit_card(index: usize, habit: &Habit) -> Element<'_, Message> {
    let today = chrono::Local::now().naive_local().date();
    let completions = habit.completions_this_period(today);
    let is_complete = completions >= habit.target();

    container(
        column![
            text(&habit.name).size(20),
            text(format!("{} / {}", completions, habit.target())).size(16),
            text(if is_complete {
                "✅ Done"
            } else {
                "⏳ In progress"
            })
            .size(14),
            button(if is_complete { "Completed" } else { "Complete" })
                .on_press(Message::Complete(index))
        ]
        .spacing(10)
        .width(Fill),
    )
    .padding(10)
    .style(container::rounded_box)
    .into()
}

fn habits_list(habits: &[Habit]) -> Element<'_, Message> {
    let cards = habits
        .iter()
        .enumerate()
        .map(|(i, habit)| habit_card(i, habit));

    column(cards).spacing(10).width(Fill).into()
}

// --- Per-screen views ---

impl LoginScreen {
    fn view(&self) -> Element<'_, Message> {
        column![
            text("Login").size(30),
            text_input("Username", &self.username).on_input(Message::UsernameChanged),
            text_input("Password", &self.password)
                .on_input(Message::PasswordChanged)
                .secure(true),
            button("Login").on_press(Message::LoginPressed),
            if let Some(err) = &self.error {
                text(err).color([1.0, 0.0, 0.0])
            } else {
                text("")
            },
        ]
        .spacing(10)
        .into()
    }
}

impl HabitsScreen {
    fn new_habit_form(&self) -> Element<'_, Message> {
        if self.habit_form.expanded {
            let combo_box = combo_box(
                &self.frequencies,
                "Choose routine...",
                self.habit_form.frequency_kind.as_ref(),
                Message::FrequencySelected,
            )
            .on_close(Message::Closed)
            .width(250);

            container(
                column![
                    toggler(self.habit_form.expanded)
                        .label("Close")
                        .on_toggle(Message::ExpandToggled),
                    row![text_input("Name", &self.habit_form.name), combo_box],
                ]
                .spacing(10),
            )
            .into()
        } else {
            row![
                toggler(self.habit_form.expanded)
                    .label("Add New")
                    .on_toggle(Message::ExpandToggled)
            ]
            .into()
        }
    }

    fn view(&self) -> Element<'_, Message> {
        // Main View Container
        container(
            column![
                header(&self.username),
                self.new_habit_form(),
                habits_list(&self.habits),
            ]
            .spacing(20)
            .width(Fill),
        )
        .padding(15)
        .center(Fill)
        .align_y(Start)
        .align_x(Center)
        .style(container::rounded_box)
        .into()
    }
}

// --- Entry point ---

fn new() -> App {
    App::default()
}

fn theme(_app: &App) -> Theme {
    Theme::TokyoNight
}

pub fn main() -> iced::Result {
    iced::application(new, App::update, App::view)
        .theme(theme)
        .run()
}
