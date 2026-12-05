use std::io;
use std::str::FromStr;

fn main() {
    println!("Temperature converter");
    println!("Select conversion type");

    loop {
        println!("Enter\n 1. C -> F\n 2. F -> C");

        let input = read_line_input();
        let choice: u32 = match parse_input(&input) {
            Some(num) => num,
            None => continue,
        };

        if choice == 1 {
            println!("Enter temperature in Celsius:");
            let raw_c = read_line_input();
            let c: i32 = match parse_input(&raw_c) {
                Some(num) => num,
                None => continue,
            };

            let f = celsius_to_fahrenheit(c);
            println!("{c}C -> {f}F");
            break;
        } else if choice == 2 {
            println!("Enter temperature in Fahrenheit:");
            let raw_f = read_line_input();
            let f: i32 = match parse_input(&raw_f) {
                Some(num) => num,
                None => continue,
            };

            let c = fahrenheit_to_celsius(f);
            println!("{f}F -> {c}C");
            break;
        } else {
            println!("Please enter 1 or 2.");
        }
    }
}

fn fahrenheit_to_celsius(f: i32) -> i32 {
    let x: i32 = f - 32;
    let y: i32 = x * 5;
    y / 9
}

fn celsius_to_fahrenheit(c: i32) -> i32 {
    let x: i32 = c * 9;
    let y: i32 = x / 5;
    y + 32
}

fn read_line_input() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input
}

fn parse_input<T>(raw: &str) -> Option<T>
where
    T: FromStr,
{
    match raw.trim().parse() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("You must enter a number");
            None
        }
    }
}
