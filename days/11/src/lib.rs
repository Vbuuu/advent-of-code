use std::{fs, str::FromStr};

#[derive(Clone, Copy)]
enum Val {
    Acc,
    Num(isize),
}

struct Step {
    a: Val,
    op: fn(isize, isize) -> isize,
    b: Val,
    condition: Option<Condition>,
}

type Condition = (Val, fn(&isize, &isize) -> bool, Val);

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn part1() -> String {
    let input = read();
    let steps = input.lines().enumerate().map(|(idx, line)| {
        let idx = idx + 1;
        let tokens = line.split_whitespace().collect::<Vec<_>>();

        let ["acc", "=", a, op, b, rest @ ..] = tokens.as_slice() else {
            panic!("{idx}: Ungültige Zeile")
        };

        let op = match *op {
            "+" => isize::wrapping_add,
            "-" => isize::wrapping_sub,
            _ => panic!("{idx}: Unbekannter operator '{op}'"),
        };

        let condition = match rest {
            [] => None,
            ["if", a, cmp, b] => {
                let cmp = match *cmp {
                    "<" => isize::lt,
                    ">" => isize::gt,
                    _ => panic!("{idx}: Unbekannter Vergleich '{cmp}'"),
                };

                Some((Val::from_str(a).unwrap(), cmp, Val::from_str(b).unwrap()))
            },
            _ => panic!("{idx}: Ungültige Bedingung"),
        };

        Step {
            a: Val::from_str(a).unwrap(),
            op,
            b: Val::from_str(b).unwrap(),
            condition,
        }
    });

    let acc = steps.fold(2026, |acc, step| step.exec(acc));

    format!("{acc}")
}

pub fn part2() -> String {
    let _input = read();

    todo!()
}

impl Val {
    pub fn get(self, acc: isize) -> isize {
        match self {
            Self::Acc => acc,
            Self::Num(num) => num,
        }
    }
}

impl Step {
    pub fn exec(&self, acc: isize) -> isize {
        match self.condition {
            Some((a, cmp, b)) if !cmp(&a.get(acc), &b.get(acc)) => acc,
            _ => (self.op)(self.a.get(acc), self.b.get(acc)),
        }
    }
}

impl FromStr for Val {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "acc" => Ok(Self::Acc),
            _ => s
                .parse()
                .map(Self::Num)
                .map_err(|_| format!("Invalider Wert '{s}'")),
        }
    }
}
