use chrono::NaiveDate;
use iced::Alignment::Start;
use iced::widget::{button, column, combo_box, container, row, text_input, toggler};
use iced::{Center, Element, Fill, FillPortion};

use iced_aw::number_input;

use crate::components::{habits_list, header};
use crate::messages::Message;
use crate::models::{FrequencyKind, Habit, NewHabit};

pub struct HabitForm {
    pub expanded: bool,
    pub selected_frequency_kind: Option<FrequencyKind>,
    pub name: String,
    pub frequency: u8,
}
impl Default for HabitForm {
    fn default() -> Self {
        HabitForm {
            frequency: 1,
            name: String::new(),
            selected_frequency_kind: Some(FrequencyKind::Daily),
            expanded: false,
        }
    }
}

pub struct HabitsScreen {
    pub username: String,
    pub habits: Vec<Habit>,
    pub frequencies: combo_box::State<FrequencyKind>,
    pub habit_form: HabitForm,
}

impl HabitsScreen {
    pub fn new(username: String) -> Self {
        HabitsScreen {
            username,
            habits: Vec::new(),
            frequencies: combo_box::State::new(FrequencyKind::ALL.to_vec()),
            habit_form: HabitForm::default(),
        }
    }
    pub fn reset(&mut self) {
        self.habit_form.frequency = 1;
        self.habit_form.selected_frequency_kind = Some(FrequencyKind::default());
        self.habit_form.name = String::new();
    }

    fn new_habit_form(&self) -> Element<'_, Message> {
        if self.habit_form.expanded {
            let frequency_selector = combo_box(
                &self.frequencies,
                "Choose routine...",
                self.habit_form.selected_frequency_kind.as_ref(),
                Message::FrequencySelected,
            )
            .on_close(Message::Closed)
            .width(FillPortion(2));

            let frequency = number_input(
                &self.habit_form.frequency,
                1..100,
                Message::FrequencyChanged,
            )
            .style(number_input::number_input::primary)
            .on_submit(Message::FrequencySubmitted)
            .step(1);

            let name = text_input("Name", &self.habit_form.name)
                .on_input(Message::NameChanged)
                .width(Fill);

            let submit = button("Submit").on_press_with(|| {
                Message::NewHabit(NewHabit {
                    name: self.habit_form.name.clone(),
                    frequency_kind: self
                        .habit_form
                        .selected_frequency_kind
                        .unwrap_or_default()
                        .to_string(),
                    frequency: self.habit_form.frequency.into(),
                })
                /*
                                Message::NewHabit(Habit {
                                    name: self.habit_form.name.clone(),
                                    frequency_kind: self.habit_form.selected_frequency_kind.unwrap_or_default(),
                                    frequency: self.habit_form.frequency,
                                    completions: Vec::new(),
                                    last_reset: NaiveDate::default(),
                                })
                */
            });

            container(
                column![
                    toggler(self.habit_form.expanded)
                        .label("Close")
                        .on_toggle(Message::ExpandToggled),
                    row![name, frequency, frequency_selector, submit].spacing(10)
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

    pub fn view(&self) -> Element<'_, Message> {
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
