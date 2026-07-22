use iced::Alignment::Start;
use iced::widget::{button, column, container, text, text_input, toggler};
use iced::{Center, Element, Fill};

use crate::components::header;
use crate::messages::Message;

#[derive(Default)]
pub struct LoginScreen {
    pub username: String,
    pub password: String,
    pub conf_password: String,
    pub error: Option<String>,
    pub loading: bool,
    pub signup_mode: bool,
    pub passwords_match: bool,
}

impl LoginScreen {
    pub fn view(&self) -> Element<'_, Message> {
        let login_button = if self.loading {
            button("Logging in...")
        } else {
            button("Login").on_press(Message::LoginPressed)
        };
        let signup_button = if self.loading {
            button("Signing up...")
        } else if !self.passwords_match {
            button("Signup")
        } else {
            button("Signup").on_press(Message::SignupPressed)
        };

        let mut content = column![
            header("New User", false),
            toggler(self.signup_mode)
                .label(if self.signup_mode { "Signup" } else { "Login" })
                .on_toggle(Message::LoginModeToggled),
            text_input("Email", &self.username).on_input(Message::UsernameChanged),
            text_input("Password", &self.password)
                .on_input(Message::PasswordChanged)
                .secure(true),
        ]
        .spacing(10)
        .max_width(600);

        if self.signup_mode {
            content = content.push(
                text_input("Confirm Password", &self.conf_password)
                    .on_input(Message::ConfPasswordChanged)
                    .secure(true),
            );
        }

        content = content.push(if self.signup_mode {
            signup_button
        } else {
            login_button
        });

        content = content.push(if let Some(err) = &self.error {
            text(err.as_str()).color([1.0, 0.0, 0.0])
        } else {
            text("")
        });
        container(content)
            .center(Fill)
            .padding(15)
            .align_y(Start)
            .align_x(Center)
            .style(container::rounded_box)
            .into()
    }
}
