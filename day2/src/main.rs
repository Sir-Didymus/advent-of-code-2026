use std::fs;

fn main() {
    let program = fs::read_to_string("input.txt").unwrap();

    let mut current = Color::Red;
    let mut distance = 0;

    for c in program.chars() {
        if c == '\n' {
            break;
        }

        let next = Color::from(c);
        distance += current.distance_until(next);
        current = next;
    }

    println!("Answer 1: {}", distance);
}

#[derive(Debug, Clone, Copy)]
#[repr(i32)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Unexpected char"),
        }
    }
}

impl Color {
    fn distance_until(self, color: Color) -> i32 {
        if color as i32 > self as i32 {
            color as i32 - self as i32
        } else {
            6 - (self as i32 - color as i32)
        }
    }
}
