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
enum Message {
    onePressed,
    twoPressed,
    threePressed,
    fourPressed,
    fivePressed,
    sixPressed,
    sevenPressed,
    eightPressed,
    ninePressed,
    clearPressed,
    zeroPressed,
    enterPressed,
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::onePressed => {
            println!("Button '1' Pressed!");
        }
        Message::twoPressed => {
            println!("Button '2' Pressed!");
        }
        Message::threePressed => {
            println!("Button '3' Pressed!");
        }
        Message::fourPressed => {
            println!("Button '4' Pressed!");
        }
        Message::fivePressed => {
            println!("Button '5' Pressed!");
        }
        Message::sixPressed => {
            println!("Button '6' Pressed!");
        }
        Message::sevenPressed => {
            println!("Button '7' Pressed!");
        }
        Message::eightPressed => {
            println!("Button '8' Pressed!");
        }
        Message::ninePressed => {
            println!("Button '9' Pressed!");
        }
        Message::clearPressed => {
            println!("Button 'Clear' Pressed!");
        }
        Message::zeroPressed => {
            println!("Button '0' Pressed!");
        }
        Message::enterPressed => {
            println!("Button 'Enter (<-) Pressed!");
        }
    }
}

fn place_at<'a>(widget: impl Into<Element<'a, Message>>, x: f32, y: f32) -> Element<'a, Message> {
    float(widget)
        .translate(move |_bounds, _viewport| Vector::new(x, y))
        .into()
}

fn view(state: &State) -> Element<'_, Message> {
    let background = container("").width(Length::Fill).height(Length::Fill);

    // Sign In Buttons
    // Testing PIN: 0721
    let button_one = place_at(button("1").on_press(Message::onePressed), 100.0, 200.0);
    let button_two = place_at(button("2").on_press(Message::twoPressed), 110.0, 200.0);
    let button_three = place_at(button("3").on_press(Message::threePressed), 120.0, 200.0);
    let button_four = place_at(button("4").on_press(Message::fourPressed), 100.0, 220.0);
    let button_five = place_at(button("5").on_press(Message::fivePressed), 110.0, 220.0);
    let button_six = place_at(button("6").on_press(Message::sixPressed), 120.0, 220.0);
    let button_seven = place_at(button("7").on_press(Message::sevenPressed), 100.0, 240.0);
    let button_eight = place_at(button("8").on_press(Message::eightPressed), 110.0, 240.0);
    let button_nine = place_at(button("9").on_press(Message::ninePressed), 120.0, 240.0);
    let button_clear = place_at(button("C").on_press(Message::clearPressed), 100.0, 260.0);
    let button_zero = place_at(button("0").on_press(Message::zeroPressed), 110.0, 260.0);
    let button_enter = place_at(button("<-").on_press(Message::enterPressed), 120.0, 260.0);

    stack![
        background,
        button_one,
        button_two,
        button_three,
        button_four,
        button_five,
        button_six,
        button_seven,
        button_eight,
        button_nine,
        button_clear,
        button_zero,
        button_enter,
    ]
    .into()
}
