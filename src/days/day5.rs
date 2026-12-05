use crate::test_println;
use std::collections::{HashSet, VecDeque};
use std::ops::Add;

pub fn solve(input: String) -> (usize, usize) {
    let buttons = input.split(" ").map(|s| {
        let s = s.replace(&['[', ']'], "");
        if s.contains('*') {
            Button::MULTI(s.get(1..).unwrap().parse().unwrap())
        } else if s.contains('/') {
            Button::DIV(s.get(1..).unwrap().parse().unwrap())
        } else if s.contains("->") {
            let (from, to) = s.split_once("->").expect("Replace button couldn't be split");
            Button::REPLACE { from: String::from(from), to: String::from(to) }
        } else if s.contains("oct") {
            Button::OCT
        } else if s.contains("bksp") {
            Button::BACKSPACE
        } else {
            Button::APPEND(String::from(s))
        }
    }).collect::<Vec<Button>>();
    test_println!("{:?}", buttons);
    let part1 = solve_part1(buttons.clone());
    let part2 = solve_part2(buttons.clone());
    (part1, part2)
}

#[derive(Debug, Clone)]
enum Button {
    APPEND(String),
    MULTI(usize),
    DIV(usize),
    REPLACE { from: String, to: String },
    OCT,
    BACKSPACE,
}

impl Button {
    fn press(&self, n: usize) -> usize {
        let result = match self {
            Button::APPEND(c) => n.to_string().add(c).parse().unwrap(),
            Button::MULTI(m) => n * m,
            Button::DIV(d) => n / d,
            Button::REPLACE { from, to } => n.to_string().replace(from, to).parse().unwrap(),
            Button::OCT => format!("{n:o}").parse().unwrap(),
            Button::BACKSPACE => n / 10,
        };
        result
    }
}

fn solve_part1(buttons: Vec<Button>) -> usize {
    let mut numbers: HashSet<usize> = HashSet::new();
    for button1 in buttons.iter() {
        numbers.insert(button1.press(0));
        for button2 in buttons.iter() {
            numbers.insert(button2.press(button1.press(0)));
            for button3 in buttons.iter() {
                numbers.insert(button3.press(button2.press(button1.press(0))));
            }
        }
    }
    numbers.iter().sum()
}

fn solve_part2(buttons: Vec<Button>) -> usize {
    let mut numbers: HashSet<usize> = HashSet::new();
    let mut stack: VecDeque<usize> = VecDeque::new();
    stack.push_front(0);
    while let Some(value) = stack.pop_front() {
        numbers
    }
    numbers.iter().sum()
} 
