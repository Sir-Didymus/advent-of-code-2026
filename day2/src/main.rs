use std::{collections::HashMap, fs};

fn main() {
    let program = fs::read_to_string("input.txt").unwrap();
    let distance = compute_distance(&program);

    println!("Answer 1: {}", distance);

    let program_maximized = maximize_distance(&program);
    let distance_maximized = compute_distance(&program_maximized);

    println!("Answer 2: {}", distance_maximized);
}

fn compute_distance(program: &str) -> i32 {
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

    distance
}

fn maximize_distance(program: &str) -> String {
    let mut occurrences: HashMap<char, u32> = HashMap::new();

    for c in program.chars() {
        if c == '\n' {
            break;
        }

        occurrences
            .entry(c)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut program_maximized = String::new();
    let mut current = Color::Red;

    loop {
        let keys: Vec<char> = occurrences.keys().copied().collect();
        if keys.is_empty() {
            break;
        }

        let max_dists = current.max_dist_colors();

        for c in max_dists.iter() {
            let color_char = char::from(*c);
            if keys.contains(&color_char) {
                program_maximized.push(color_char);
                occurrences
                    .entry(color_char)
                    .and_modify(|count| *count -= 1);

                if *occurrences.get(&color_char).unwrap() == 0 {
                    occurrences.remove(&color_char);
                }

                current = *c;
                break;
            } else {
                continue;
            }
        }
    }

    program_maximized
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

impl From<Color> for char {
    fn from(value: Color) -> Self {
        match value {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

impl From<i32> for Color {
    fn from(value: i32) -> Self {
        match value {
            0 => Color::Red,
            1 => Color::Orange,
            2 => Color::Yellow,
            3 => Color::Green,
            4 => Color::Blue,
            5 => Color::Violet,
            _ => panic!("Unexpected color number"),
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

    fn max_dist_colors(self) -> [Color; 6] {
        (1..=6)
            .rev()
            .map(|i| Color::from((self as i32 + i) % 6))
            .collect::<Vec<Color>>()
            .as_slice()
            .try_into()
            .unwrap()
    }
}
