use iced::widget::{button, column, container, row, rule, space, text};
use iced::{Center, Element, Fill};

use crate::messages::Message;
use crate::models::Habit;

pub fn header(username: &str) -> Element<'_, Message> {
    column![
        row![
            text(format!("Welcome, {}", username)).size(24),
            space().width(Fill),
            button("Logout").on_press(Message::Logout),
        ]
        .align_y(Center)
        .width(Fill),
        rule::horizontal(3)
    ]
    .spacing(5)
    .into()
}

pub fn habit_card(index: usize, habit: &Habit) -> Element<'_, Message> {
    let today = chrono::Local::now().naive_local().date();
    let completions = habit.completions_this_period(today);
    let is_complete = completions >= habit.frequency;

    container(
        column![
            text(&habit.name).size(20),
            text(format!("{} / {}", completions, habit.frequency)).size(16),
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

pub fn habits_list(habits: &[Habit]) -> Element<'_, Message> {
    let cards = habits
        .iter()
        .enumerate()
        .map(|(i, habit)| habit_card(i, habit));

    column(cards).spacing(10).width(Fill).into()
}
