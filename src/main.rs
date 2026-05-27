mod components;
mod database;
mod messages;
mod models;
mod screens;

use iced::{Element, Task, Theme};
use messages::Message;
use screens::{HabitsScreen, LoginScreen};
use std::env;
use std::sync::Arc;

use database::HabitDb;

struct App {
    db: Arc<HabitDb>,
    screen: Screen,
}

enum Screen {
    Login(LoginScreen),
    Habits(HabitsScreen),
}

impl App {
    fn new(db: Arc<HabitDb>) -> Self {
        App {
            db,
            screen: Screen::Habits(HabitsScreen::new(String::from("James"))),
        }
    }
    fn update(&mut self, message: Message) -> iced::Task<messages::Message> {
        match &mut self.screen {
            Screen::Login(screen) => match message {
                Message::UsernameChanged(v) => {
                    screen.username = v;
                    Task::none()
                }
                Message::PasswordChanged(v) => {
                    screen.password = v;
                    Task::none()
                }
                Message::LoginPressed => {
                    if screen.username == "admin" && screen.password == "pass" {
                        self.screen = Screen::Habits(HabitsScreen::new(screen.username.clone()));
                    } else {
                        screen.error = Some(String::from("Invalid credentials"));
                    }
                    Task::none()
                }
                _ => Task::none(),
            },

            Screen::Habits(screen) => match message {
                Message::Complete(i) => {
                    if let Some(habit) = screen.habits.get_mut(i) {
                        habit.complete();
                    }
                    Task::none()
                }
                Message::Logout => {
                    self.screen = Screen::Login(LoginScreen::default());

                    Task::none()
                }
                Message::ResetPeriods(_today) => {
                    for _habit in &mut screen.habits {
                        todo!();
                    }
                    Task::none()
                }
                Message::FrequencySelected(freq) => {
                    screen.habit_form.selected_frequency_kind = Some(freq);
                    Task::none()
                }
                Message::ExpandToggled(is_expanded) => {
                    screen.habit_form.expanded = is_expanded;
                    Task::none()
                }
                Message::FrequencyChanged(val) => {
                    screen.habit_form.frequency = val;
                    Task::none()
                }
                Message::FrequencySubmitted => Task::none(),
                Message::NameChanged(name) => {
                    screen.habit_form.name = name;
                    Task::none()
                }
                Message::NewHabit(new_habit) => {
                    let db = Arc::clone(&self.db);
                    return Task::perform(
                        async move { db.create_habit(new_habit).await.unwrap() },
                        Message::HabitCreated,
                    );
                }
                Message::HabitCreated(habit) => {
                    screen.habits.push(habit);
                    HabitsScreen::reset(screen);
                    Task::none()
                }
                Message::Closed => Task::none(),
                _ => Task::none(),
            },
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match &self.screen {
            Screen::Login(screen) => screen.view(),
            Screen::Habits(screen) => screen.view(),
        }
    }
}

fn theme(_app: &App) -> Theme {
    Theme::TokyoNight
}

#[tokio::main]
async fn main() -> iced::Result {
    let db_url = env::var("DATABASE_URL").unwrap();
    let db = Arc::new(
        HabitDb::new(&db_url)
            .await
            .expect("Failed to connect to DB."),
    );
    iced::application(move || App::new(db.clone()), App::update, App::view)
        .theme(theme)
        .font(iced_aw::ICED_AW_FONT_BYTES)
        .run()
}
