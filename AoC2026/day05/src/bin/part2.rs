use std::{collections::HashSet, str::FromStr};

#[derive(Clone, Debug)]
enum Button {
    Push(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Backspace,
    Octal,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match &s[1..s.len() - 1] {
            s if let Ok(num) = s.parse() => Button::Push(num),
            s if let Some((from, to)) = s.split_once("->") => {
                Button::Replace(from.to_string(), to.to_string())
            }
            s if let Some(s) = s.strip_prefix('*') => Button::Multiply(s.parse().unwrap()),
            s if let Some(s) = s.strip_prefix('/') => Button::Divide(s.parse().unwrap()),
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => unreachable!(),
        })
    }
}
impl Button {
    fn press(&self, screen: usize) -> usize {
        let new_screen = match self {
            Button::Push(n) => screen * 10 + *n,
            Button::Multiply(n) => screen * *n,
            Button::Divide(n) => screen / *n,
            Button::Replace(from, to) => screen.to_string().replace(from, to).parse().unwrap(),
            Button::Backspace => screen / 10,
            Button::Octal => format!("{screen:o}").parse().unwrap(),
        };
        if new_screen > 9999 {
            screen
        } else {
            new_screen
        }
    }
}

fn main() {
    // let input = include_str!("input.test.txt");
    let input = include_str!("input.txt");
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(|l| l.parse().unwrap())
        .collect();

    let mut visited = HashSet::new();
    let screen = 0;
    explore(screen, &mut visited, &buttons);
    let total: usize = visited.iter().sum();
    println!("{total}");
}

fn explore(screen: usize, visited: &mut HashSet<usize>, buttons: &[Button]) {
    for b in buttons {
        let new_screen = b.press(screen);
        if new_screen != screen && !visited.contains(&new_screen) {
            visited.insert(new_screen);
            explore(new_screen, visited, buttons);
        }
    }
}
