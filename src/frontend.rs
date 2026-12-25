// Imports (from cargo)
use iced::alignment::Horizontal;
use iced::widget::{button, container, float, rule, stack, text};
use iced::{Element, Length, Size, Vector, window};
use std::fs;
use serde::Deserialize;

// Merry Christmas :3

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

struct State {
    pin_string: String,
    tries_left: u8,
    master_pin: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pin_string: String::from("Enter Pin..."),
            tries_left: 3,
            master_pin: read_json("master_pin").expect("Failed to load master_pin from passwords.json"),
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    OnePressed,
    TwoPressed,
    ThreePressed,
    FourPressed,
    FivePressed,
    SixPressed,
    SevenPressed,
    EightPressed,
    NinePressed,
    ClearPressed,
    ZeroPressed,
    EnterPressed,
}

fn update(state: &mut State, message: Message) {
    let mut append_digit = |digit: char| {
        if state.tries_left > 0 {
            if state.pin_string == "Enter Pin..." {
                state.pin_string.clear();
            }
            state.pin_string.push(digit);
        } else {
            state.pin_string = String::from("Too many incorrect attempts...");
        }
    };

    match message {
        Message::OnePressed => {
            println!("Button '1' Pressed!");
            append_digit('1');
        }
        Message::TwoPressed => {
            println!("Button '2' Pressed!");
            append_digit('2');
        }
        Message::ThreePressed => {
            println!("Button '3' Pressed!");
            append_digit('3');
        }
        Message::FourPressed => {
            println!("Button '4' Pressed!");
            append_digit('4');
        }
        Message::FivePressed => {
            println!("Button '5' Pressed!");
            append_digit('5');
        }
        Message::SixPressed => {
            println!("Button '6' Pressed!");
            append_digit('6');
        }
        Message::SevenPressed => {
            println!("Button '7' Pressed!");
            append_digit('7');
        }
        Message::EightPressed => {
            println!("Button '8' Pressed!");
            append_digit('8');
        }
        Message::NinePressed => {
            println!("Button '9' Pressed!");
            append_digit('9');
        }
        Message::ClearPressed => {
            println!("Button 'Clear' Pressed!");
            state.pin_string = String::from("Enter Pin...");
        }
        Message::ZeroPressed => {
            println!("Button '0' Pressed!");
            append_digit('0');
        }
        Message::EnterPressed => {
            println!("Button 'Enter (<) Pressed!");

            if state.pin_string == state.master_pin {
                println!("Master PIN Accepted!");
            } else {
                println!("Invalid Master PIN: {}", state.pin_string);
                state.pin_string = String::from("Enter Pin...");

                // Locking if too many incorrect attempts.
                state.tries_left -= 1;
                if state.tries_left <= 0 {
                    println!("Out of tries! Locking Keys...");
                    std::process::exit(0);
                } else {
                    println!("Tries Left: {}", state.tries_left);
                }
            }
        }
    }
}

fn place_at<'a>(widget: impl Into<Element<'a, Message>>, x: f32, y: f32) -> Element<'a, Message> {
    float(widget)
        .translate(move |_bounds, _viewport| Vector::new(x, y))
        .into()
}

#[derive(Debug, Deserialize, Clone)]
struct PasswordEntry {
    name: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct Contents {
    pin: String,
    passwords: Vec<PasswordEntry>,
}

fn read_json(returns: &str) -> Result<String, Box<dyn std::error::Error>> {
    let content = fs::read_to_string("passwords.json")?;
    let data: Contents = serde_json::from_str(&content)?;

    match returns {
        "master_pin" => Ok(data.pin),
        name => {
            if let Some(entry) = data.passwords.iter().find(|p| p.name == name) {
                Ok(entry.password.clone())
            } else {
                Err(format!("No entry found for: '{}'", name).into())
            }
        }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let background = container("").width(Length::Fill).height(Length::Fill);

    //////////////////////////
    // Sign In PIN & Answer
    ///////////////////////
    // Sign In Buttons
    let pad_x = 50.0f32;
    let pad_y = 100.0f32;
    let dist = 45.0f32;

    // Row 1
    let button_one = place_at(button("1").on_press(Message::OnePressed), pad_x, pad_y);
    let button_two = place_at(
        button("2").on_press(Message::TwoPressed),
        pad_x + dist,
        pad_y,
    );
    let button_three = place_at(
        button("3").on_press(Message::ThreePressed),
        pad_x + (dist * 2.0),
        pad_y,
    );

    // Row 2
    let button_four = place_at(
        button("4").on_press(Message::FourPressed),
        pad_x,
        pad_y + dist,
    );
    let button_five = place_at(
        button("5").on_press(Message::FivePressed),
        pad_x + dist,
        pad_y + dist,
    );
    let button_six = place_at(
        button("6").on_press(Message::SixPressed),
        pad_x + (dist * 2.0),
        pad_y + dist,
    );

    // Row 3
    let button_seven = place_at(
        button("7").on_press(Message::SevenPressed),
        pad_x,
        pad_y + (dist * 2.0),
    );
    let button_eight = place_at(
        button("8").on_press(Message::EightPressed),
        pad_x + dist,
        pad_y + (dist * 2.0),
    );
    let button_nine = place_at(
        button("9").on_press(Message::NinePressed),
        pad_x + (dist * 2.0),
        pad_y + (dist * 2.0),
    );

    // Row 4
    let button_clear = place_at(
        button("C").on_press(Message::ClearPressed),
        pad_x,
        pad_y + (dist * 3.0),
    );
    let button_zero = place_at(
        button("0").on_press(Message::ZeroPressed),
        pad_x + dist,
        pad_y + (dist * 3.0),
    );
    let button_enter = place_at(
        button("<").on_press(Message::EnterPressed),
        pad_x + (dist * 2.0),
        pad_y + (dist * 3.0),
    );

    // Sign In Label
    let button_width = 28.0f32;
    let pin_width = (dist * 2.0) + button_width;

    let pin_label = place_at(
        container(
            text(&state.pin_string)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .width(Length::Fixed(pin_width)),
        pad_x,
        pad_y - (dist / 1.75),
    );

    let vertical_seperator = place_at(
        container(rule::vertical(2)).height(360),
        pad_x + (dist * 4.0),
        0.0,
    ); // The seperator between the passwords and the pin

    // Temporary (gets removed at login)
    // And thus it is fine if it becomes uncentered, with additional changes in future versions.
    let login_notifier = place_at(
        container(text("Enter PIN to unlock password selection")),
        pad_x + (dist * 5.5),
        180.0,
    ); // `180.0` is the result of 360.0 (SY) / 2.0

    let password_list = place_at(text(read_json("passwords")), pad_x + (dist * 4.5), 100.0);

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
        pin_label,
        vertical_seperator,
        login_notifier,
        password_list,
    ]
    .into()
}
