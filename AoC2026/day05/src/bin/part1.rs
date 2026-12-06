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
    fn press(&self, screen: &mut usize) {
        match self {
            Button::Push(n) => *screen = *screen * 10 + *n,
            Button::Multiply(n) => *screen *= *n,
            Button::Divide(n) => *screen /= *n,
            Button::Replace(from, to) => {
                *screen = screen.to_string().replace(from, to).parse().unwrap();
            }
            Button::Backspace => *screen /= 10,
            Button::Octal => *screen = format!("{screen:o}").parse().unwrap(),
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
    let mut set = HashSet::new();
    let mut combinations = Vec::new();
    for i in 0..buttons.len() {
        combinations.push(vec![i]);
        for j in 0..buttons.len() {
            combinations.push(vec![i, j]);
            for k in 0..buttons.len() {
                combinations.push(vec![i, j, k]);
            }
        }
    }

    for p in combinations {
        let mut screen = 0;
        for b in p {
            buttons[b].press(&mut screen);
        }
        if !set.contains(&screen) {
            set.insert(screen);
        }
    }
    let total: usize = set.iter().sum();
    println!("{total}");
}
