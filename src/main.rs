mod components;
mod messages;
mod models;
mod screens;

use iced::{Element, Theme};
use iced_aw::ICED_AW_FONT_BYTES;

use messages::Message;
use screens::{HabitsScreen, LoginScreen};

enum App {
    Login(LoginScreen),
    Habits(HabitsScreen),
}

impl Default for App {
    fn default() -> Self {
        App::Habits(HabitsScreen::new(String::from("James")))
    }
}

impl App {
    fn update(&mut self, message: Message) {
        match self {
            App::Login(screen) => match message {
                Message::UsernameChanged(v) => screen.username = v,
                Message::PasswordChanged(v) => screen.password = v,
                Message::LoginPressed => {
                    if screen.username == "admin" && screen.password == "pass" {
                        *self = App::Habits(HabitsScreen::new(screen.username.clone()));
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
                Message::ResetPeriods(_today) => {
                    for _habit in &mut screen.habits {
                        todo!();
                    }
                }
                Message::FrequencySelected(freq) => {
                    screen.habit_form.selected_frequency_kind = Some(freq)
                }
                Message::ExpandToggled(is_expanded) => screen.habit_form.expanded = is_expanded,
                Message::FrequencyChanged(val) => screen.habit_form.frequency = val,
                Message::FrequencySubmitted => {}
                Message::NameChanged(name) => screen.habit_form.name = name,
                Message::NewHabit(habit) => {
                    screen.habits.push(habit);
                    HabitsScreen::reset(screen);
                }
                Message::Closed => {}
                _ => {}
            },
        }
    }

    fn view(&self) -> Element<'_, Message> {
        match self {
            App::Login(screen) => screen.view(),
            App::Habits(screen) => screen.view(),
        }
    }
}

fn new() -> App {
    App::default()
}

fn theme(_app: &App) -> Theme {
    Theme::TokyoNight
}

pub fn main() -> iced::Result {
    iced::application(new, App::update, App::view)
        .theme(theme)
        .font(iced_aw::ICED_AW_FONT_BYTES)
        .run()
}
