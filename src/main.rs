use enigo::{Enigo, Keyboard, Settings}; // For injection
use std::io::{Write, stdin, stdout}; // For passwords.json reader
use std::{thread, time::Duration};

#[allow(unused_imports)]
use std::fs; // For reading the JSON

mod frontend; // What the user sees

pub const SHIFT: u8 = 0x02;
pub const ALTGR: u8 = 0x40;
pub type Report = [u8; 8];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub modifier: u8,
    pub code: u8,
}

pub fn uk(c: char) -> Option<Key> {
    let k = |modifier, code| Some(Key { modifier, code });
    match c {
        'a'..='z' => k(0, 0x04 + (c as u8 - b'a')),
        //'A'..='Z' => k(SHIFT, 0x04 + (c as u8 - b'A')), Depreciated (Capital Letters not working (#1))
        '1'..='9' => k(0, 0x1E + (c as u8 - b'1')),
        '0' => k(0, 0x27),
        ' ' => k(0, 0x2C),
        '\t' => k(0, 0x2B),
        '\n' => k(0, 0x28),
        '-' => k(0, 0x2D),
        '_' => k(SHIFT, 0x2D),
        '=' => k(0, 0x2E),
        '+' => k(SHIFT, 0x2E),
        '[' => k(0, 0x2F),
        '{' => k(SHIFT, 0x2F),
        ']' => k(0, 0x30),
        '}' => k(SHIFT, 0x30),
        '#' => k(0, 0x32),
        '~' => k(SHIFT, 0x32),
        ';' => k(0, 0x33),
        ':' => k(SHIFT, 0x33),
        '\'' => k(0, 0x34),
        '@' => k(SHIFT, 0x34),
        '`' => k(ALTGR, 0x35),
        ',' => k(0, 0x36),
        '<' => k(SHIFT, 0x36),
        '.' => k(0, 0x37),
        '>' => k(SHIFT, 0x37),
        '/' => k(0, 0x38),
        '?' => k(SHIFT, 0x38),
        '\\' => k(0, 0x64),
        '|' => k(SHIFT, 0x64),
        '!' => k(SHIFT, 0x1E),
        '"' => k(SHIFT, 0x1F),
        '£' => k(SHIFT, 0x20),
        '$' => k(SHIFT, 0x21),
        '%' => k(SHIFT, 0x22),
        '^' => k(SHIFT, 0x23),
        '&' => k(SHIFT, 0x24),
        '*' => k(SHIFT, 0x25),
        '(' => k(SHIFT, 0x26),
        ')' => k(SHIFT, 0x27),
        _ => None,
    }
}

pub fn encode(text: &str) -> impl Iterator<Item = Result<[Report; 2], char>> + '_ {
    text.chars().map(|c| {
        let key = uk(c).ok_or(c)?;
        Ok([[key.modifier, 0, key.code, 0, 0, 0, 0, 0], [0; 8]])
    })
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = match h as u32 {
        0..=59 => (c, x, 0.0),
        60..=119 => (x, c, 0.0),
        120..=179 => (0.0, c, x),
        180..=239 => (0.0, x, c),
        240..=299 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    (
        ((r1 + m) * 255.0) as u8,
        ((g1 + m) * 255.0) as u8,
        ((b1 + m) * 255.0) as u8,
    )
}

fn print_rainbow_banner(text: &str) {
    let max_width = text
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(1) as f32;

    for line in text.lines() {
        for (col, ch) in line.chars().enumerate() {
            if ch == ' ' {
                print!(" ");
            } else {
                let hue = (col as f32 / max_width) * 360.0;
                let (r, g, b) = hsv_to_rgb(hue, 0.85, 1.0);
                print!("\x1b[1;38;2;{};{};{}m{}", r, g, b, ch);
            }
        }
        println!("\x1b[0m");
    }
}

#[allow(dead_code)]
fn inject(to_inject: String) {
    println!("Attempting to Inject: {}", to_inject);
    println!("Injecting '{}' in 5...", to_inject);
    thread::sleep(Duration::from_secs(5));

    for (ch, result) in to_inject.chars().zip(encode(&to_inject)) {
        match result {
            Ok([down, up]) => println!("down {:02x?} - up {:02x?} - letter {:?}", down, up, ch),

            Err(c) => {
                eprintln!("Err: no key mapping for {:?}", c);
                return;
            }
        }
    }

    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    enigo.text(&to_inject).unwrap();

    println!("Done.");
}

pub fn main() {
    // CLI logo
    let banner = include_str!("bootBanner.txt");
    print_rainbow_banner(banner);

    // Open frontend (uses iced)
    let _ = frontend::run_ui();

    inject(String::from("hello there"));

    // Undo this major comment before publish
    /*


    let injection: &str; // What is going to be injected

    // THis script taken from the STD solution of: https://users.rust-lang.org/t/how-to-get-user-input/5176/2
    let mut input = String::new();
    print!("Inject ->: ");
    let _ = stdout().flush();
    stdin()
        .read_line(&mut input)
        .expect("Did not enter a correct string");

    if let Some('\n') = input.chars().next_back() {
        input.pop();
    }
    if let Some('\r') = input.chars().next_back() {
        input.pop();
    }

    println!("User entered: {}", input);

    injection = &input;

    // Inject

    */
}
