use std::{collections::HashSet, fs, isize, str::FromStr};

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(isize),
    Multiply(isize),
    Divide(isize),
    Replace { instance: isize, with: isize },
    Oct,
    Backspace,
}

#[derive(Debug, Clone, Copy)]
struct Field {
    buffer: isize,
}

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split(' ')
        .map(|string| Button::from_str(string.trim_matches(|c| c == '[' || c == ']')).unwrap())
        .collect()
}

pub fn part1() -> String {
    let input = read();
    let buttons = parse_buttons(&input);
    let mut values = HashSet::new();

    for btn_1 in &buttons {
        for btn_2 in &buttons {
            for btn_3 in &buttons {
                let mut field = Field::new();

                field.do_instruction(btn_1);
                field.do_instruction(btn_2);
                field.do_instruction(btn_3);

                values.insert(field.buffer);
            }
        }
    }

    format!("{sum}", sum = values.iter().sum::<isize>())
}

pub fn part2() -> String {
    let input = read();
    let buttons = parse_buttons(&input);
    let mut values = HashSet::new();
    let mut todo = vec![Field::new()];

    while let Some(field) = todo.pop() {
        for btn in &buttons {
            let mut next = field;
            next.do_instruction(btn);

            if next.buffer < 10000 && values.insert(next.buffer) {
                todo.push(next);
            }
        }
    }

    format!("{sum}", sum = values.iter().sum::<isize>())
}

impl Field {
    pub fn new() -> Self { Self { buffer: 0 } }

    pub fn do_instruction(&mut self, instruction: &Button) {
        match instruction {
            Button::Append(with) => {
                self.buffer *= 10;
                self.buffer += with;
            },
            Button::Multiply(with) => {
                self.buffer *= with;
            },
            Button::Divide(with) => {
                self.buffer /= with;
            },
            Button::Oct => {
                self.buffer = format!("{buffer:o}", buffer = self.buffer).parse().unwrap();
            },
            Button::Backspace => {
                self.buffer /= 10;
            },
            Button::Replace {
                instance: from,
                with: to,
            } => {
                self.buffer = self
                    .buffer
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse()
                    .unwrap();
            },
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "oct" => Ok(Self::Oct),
            "bksp" => Ok(Self::Backspace),
            _ if s.len() == 1
                && let Ok(number) = s.parse::<isize>() =>
            {
                Ok(Button::Append(number))
            },
            _ if s.len() == 2
                && let Some(rest) = s.strip_prefix('*')
                && let Some(digit) = rest.chars().next().and_then(|c| c.to_digit(10)) =>
            {
                Ok(Button::Multiply(digit as isize))
            },
            _ if s.len() == 2
                && let Some(rest) = s.strip_prefix('/')
                && let Some(digit) = rest.chars().next().and_then(|c| c.to_digit(10)) =>
            {
                Ok(Button::Divide(digit as isize))
            },
            _ if s.len() == 4
                && let Some((left, right)) = s.split_once("->")
                && let Ok(instance) = left.parse::<isize>()
                && let Ok(with) = right.parse::<isize>() =>
            {
                Ok(Button::Replace { instance, with })
            },
            _ => Err(format!("Invalid input. '{s}' is not a valid instruction")),
        }
    }
}
