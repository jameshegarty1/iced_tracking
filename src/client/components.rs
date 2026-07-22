use iced::widget::{button, column, container, row, rule, space, text};
use iced::{Background, Border, Center, Color, Element, Fill, Shadow};

use crate::messages::Message;
use iced_habits::models::Habit;

pub fn header(username: &str, logged_in: bool) -> Element<'_, Message> {
    let mut header = row![
        if logged_in {
            text(format!("Welcome, {}", username)).size(24)
        } else {
            text("Welcome").size(24)
        },
        space().width(Fill),
    ]
    .align_y(Center)
    .width(Fill);

    if logged_in {
        header = header.push(button("Logout").on_press(Message::Logout));
    }

    column![header, rule::horizontal(3)].spacing(5).into()
}

fn habit_button_style(
    theme: &iced::Theme,
    status: button::Status,
    complete: bool,
) -> button::Style {
    let base_color = if complete {
        Color::from_rgb(0.22, 0.6, 0.35)
    } else {
        Color::from_rgb(0.2, 0.45, 0.9)
    };

    let bg_color = match status {
        button::Status::Hovered => Color {
            a: 0.85,
            ..base_color
        },
        button::Status::Pressed => Color {
            a: 0.7,
            ..base_color
        },
        button::Status::Disabled => Color {
            a: 0.4,
            ..base_color
        },
        button::Status::Active => base_color,
    };

    button::Style {
        background: Some(Background::Color(bg_color)),
        text_color: Color::WHITE,
        border: Border {
            color: if complete {
                Color::from_rgb(0.15, 0.45, 0.25)
            } else {
                Color::from_rgb(0.1, 0.3, 0.75)
            },
            width: 1.5,
            radius: 8.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.15),
            offset: iced::Vector { x: 0.0, y: 2.0 },
            blur_radius: 4.0,
        },
        snap: true,
    }
}

pub fn recent_periods<'a>(habit: &Habit) -> Element<'a, Message> {
    // Get last N periods
    row![].into()
}

pub fn habit_button<'a>(habit: &Habit, index: usize) -> Element<'a, Message> {
    let today = chrono::Local::now().naive_local().date();
    let completions = habit.completions_this_period(today);
    let is_complete = completions >= habit.frequency;

    let label = if is_complete {
        format!("✓ {}", habit.name)
    } else {
        format!("+ {}", habit.name)
    };

    row![
        button(row![text(label).size(15),])
            .style(move |theme, status| habit_button_style(theme, status, is_complete))
            .on_press(Message::Complete(index))
            .padding([8, 16]),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center)
    .into()
}

pub fn habit_card(index: usize, habit: &Habit) -> Element<'_, Message> {
    let today = chrono::Local::now().naive_local().date();
    let completions = habit.completions_this_period(today);
    let is_complete = completions >= habit.frequency;
    let progress = format!("{}/{}", completions, habit.frequency);

    container(row![
        column![
            text(&habit.name).size(20),
            text(progress).size(14).color(if is_complete {
                Color::from_rgb(0.22, 0.6, 0.35)
            } else {
                Color::from_rgb(0.5, 0.5, 0.5)
            }),
            habit_button(habit, index)
        ]
        .spacing(10)
        .width(Fill),
        //        column![recent_periods()]
    ])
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
