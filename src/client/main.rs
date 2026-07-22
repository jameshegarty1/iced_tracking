mod api;
mod components;
mod messages;
mod screens;

use api::ApiClient;
use iced::{Element, Font, Task, Theme};
use messages::Message;
use screens::{HabitsScreen, LoginScreen};

const ARGON_FONT: &[u8] = include_bytes!("../../assets/MonaspaceArgonFrozen-Regular.ttf");
const ARGON_FONT_BOLD: &[u8] = include_bytes!("../../assets/MonaspaceArgonFrozen-Bold.ttf");

struct App {
    api: ApiClient,
    token: Option<String>,
    screen: Screen,
}

enum Screen {
    Login(LoginScreen),
    Habits(HabitsScreen),
}

impl App {
    fn new() -> (Self, Task<Message>) {
        let api_url =
            std::env::var("API_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
        let app = App {
            api: ApiClient::new(&api_url),
            token: None,
            screen: Screen::Login(LoginScreen::default()),
        };
        (app, Task::none())
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match &mut self.screen {
            Screen::Login(screen) => match message {
                Message::UsernameChanged(v) => {
                    screen.username = v;
                    screen.error = None;
                    Task::none()
                }
                Message::PasswordChanged(v) => {
                    screen.password = v;
                    screen.error = None;
                    if screen.signup_mode {
                        screen.passwords_match = screen.password == screen.conf_password;
                    }
                    Task::none()
                }
                Message::ConfPasswordChanged(v) => {
                    screen.conf_password = v;
                    screen.error = None;
                    screen.passwords_match = screen.password == screen.conf_password;
                    Task::none()
                }
                Message::LoginModeToggled(v) => {
                    screen.signup_mode = v;
                    if !screen.signup_mode {
                        screen.conf_password = String::default();
                        screen.passwords_match = false;
                    }
                    Task::none()
                }
                Message::LoginPressed => {
                    screen.loading = true;
                    screen.error = None;

                    let api = self.api.clone();
                    let email = screen.username.clone();
                    let password = screen.password.clone();

                    Task::perform(async move { api.login(email, password).await }, |result| {
                        Message::LoginResult(result.map_err(|e| e.to_string()))
                    })
                }
                Message::SignupPressed => {
                    screen.loading = true;
                    screen.error = None;

                    let api = self.api.clone();
                    let email = screen.username.clone();
                    let password = screen.password.clone();

                    Task::perform(async move { api.signup(email, password).await }, |result| {
                        Message::SignupResult(result.map_err(|e| e.to_string()))
                    })
                }
                Message::LoginResult(result) => {
                    screen.loading = false;
                    match result {
                        Ok(auth) => {
                            let token = auth.token.clone();
                            self.token = Some(token.clone());
                            self.screen = Screen::Habits(HabitsScreen::new(auth.user.email));

                            // Load habits
                            let api = self.api.clone();
                            Task::perform(async move { api.list_habits(&token).await }, |result| {
                                Message::HabitsLoaded(result.map_err(|e| e.to_string()))
                            })
                        }
                        Err(e) => {
                            screen.error = Some(e);
                            Task::none()
                        }
                    }
                }
                Message::SignupResult(result) => {
                    screen.loading = false;
                    match result {
                        Ok(auth) => {
                            let token = auth.token.clone();
                            self.token = Some(token.clone());
                            self.screen = Screen::Habits(HabitsScreen::new(auth.user.email));

                            // Load habits
                            let api = self.api.clone();
                            Task::perform(async move { api.list_habits(&token).await }, |result| {
                                Message::HabitsLoaded(result.map_err(|e| e.to_string()))
                            })
                        }
                        Err(e) => {
                            screen.error = Some(e);
                            Task::none()
                        }
                    }
                }
                _ => Task::none(),
            },

            Screen::Habits(screen) => match message {
                Message::HabitsLoaded(result) => {
                    match result {
                        Ok(habits) => screen.habits = habits,
                        Err(e) => screen.error = Some(e),
                    }
                    Task::none()
                }
                Message::Complete(i) => {
                    if let (Some(habit), Some(token)) = (screen.habits.get(i), &self.token) {
                        let api = self.api.clone();
                        let token = token.clone();
                        let habit_id = habit.id;

                        Task::perform(
                            async move { api.complete_habit(&token, habit_id).await },
                            |result| Message::HabitCompleted(result.map_err(|e| e.to_string())),
                        )
                    } else {
                        Task::none()
                    }
                }
                Message::HabitCompleted(result) => {
                    match result {
                        Ok(updated) => {
                            if let Some(h) = screen.habits.iter_mut().find(|h| h.id == updated.id) {
                                *h = updated;
                            }
                        }
                        Err(e) => screen.error = Some(e),
                    }
                    Task::none()
                }
                Message::Logout => {
                    self.token = None;
                    self.screen = Screen::Login(LoginScreen::default());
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
                    if let Some(token) = &self.token {
                        let api = self.api.clone();
                        let token = token.clone();

                        Task::perform(
                            async move { api.create_habit(&token, new_habit).await },
                            |result| Message::HabitCreated(result.map_err(|e| e.to_string())),
                        )
                    } else {
                        Task::none()
                    }
                }
                Message::HabitCreated(result) => {
                    match result {
                        Ok(habit) => {
                            screen.habits.push(habit);
                            screen.reset();
                        }
                        Err(e) => screen.error = Some(e),
                    }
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

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .theme(theme)
        .font(ARGON_FONT)
        .font(ARGON_FONT_BOLD)
        .font(iced_aw::ICED_AW_FONT_BYTES)
        .default_font(Font::with_name("Monaspace Argon Frozen"))
        .run()
}
