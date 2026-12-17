use enigo::{Enigo, Keyboard, Settings}; // For injection
use std::io::{stdin, stdout, Write}; // TMP (until C frontend is written)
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

pub fn main() {
    // Open frontend (uses iced)
    frontend::run_ui();

    // CLI Logo because why not
    // Homage to a good friend.
    let banner = r#"
              ||
              ||________________________________________________________________________
              ||       |     ____              _   ____             _                   \
      [=======||=======|=== | __ )  ___   ___ | |_|  _ \ _   _  ___| | ___   _ ==========|=========>
              ||       |    |  _ \ / _ \ / _ \| __| | | | | | |/ __| |/ / | | |         /
              ||       |    | |_) | (_) | (_) | |_| |_| | |_| | (__|   <| |_| |        /
              ||_______|____|____/ \___/ \___/ \__|____/ \__,_|\___|_|\_\\__, |_______/
              ||                                                         |___/
              # BOOT DUCKY - (v0.1d)
              #--------------------------
              # A password manager mixed with a custom linux kernal live ISO
              #
              # This project is inteneded for building a small lightweight password manager (via
              # injection) and a simple operating system for on-the-go users who can't spend that
              # long typing in passwords every 5 minutes on seperate machines.
              #
              # To see how it works and how to use it, visit:
              # https://github/BallpointByro/BootDucky
    "#;
    print!("\x1b[1;36m{}\x1b[0m", banner);

    let injection: &str; // What is going to be injected

    // THis script taken from the STD solution of: https://users.rust-lang.org/t/how-to-get-user-input/5176/2
    let mut input = String::new();
    println!("Inject ->: ");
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
    println!("Injecting '{}' in 5...", injection);
    thread::sleep(Duration::from_secs(5));

    for (ch, result) in injection.chars().zip(encode(injection)) {
        match result {
            Ok([down, up]) => println!("down {:02x?} - up {:02x?} - letter {:?}", down, up, ch),

            Err(c) => {
                eprintln!("Err: no key mapping for {:?}", c);
                return;
            }
        }
    }

    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    enigo.text(injection).unwrap();

    println!("Done.");
}
