use iced::alignment::{Horizontal, Vertical};
use iced::widget::{button, container, float, pick_list, stack, text};
use iced::{Element, Length, Size, Vector, window};

pub fn run_ui() -> iced::Result {
    iced::application(State::default, update, view)
        .title("BootDucky")
        .window(window::Settings {
            size: Size::new(640.0, 360.0),
            resizable: false,
            ..window::Settings::default()
        })
        .run()
}

struct State {}

impl Default for State {
    fn default() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone)]
enum Message {}

fn update(state: &mut State, message: Message) {
    match message {}
}

fn place_at<'a>(widget: impl Into<Element<'a, Message>>, x: f32, y: f32) -> Element<'a, Message> {
    float(widget)
        .translate(move |_bounds, _viewport| Vector::new(x, y))
        .into()
}

fn view(state: &State) -> Element<'_, Message> {
    let background = container("").width(Length::Fill).height(Length::Fill);

    stack![background,].into()
}
