use iced::widget::{button, column, text, text_input};
use iced::Element;

use crate::messages::Message;

#[derive(Default)]
pub struct LoginScreen {
    pub username: String,
    pub password: String,
    pub error: Option<String>,
}

impl LoginScreen {
    pub fn view(&self) -> Element<'_, Message> {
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
