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

const MIN_ID: isize = isize::MIN / 2;
const MAX_ID: isize = isize::MAX / 2;

type Condition = (Val, fn(&isize, &isize) -> bool, Val);

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn parse() -> Vec<Step> {
    let input = read();
    input
        .lines()
        .enumerate()
        .map(|(idx, line)| {
            let idx = idx + 1;

            Step::from_str(line)
                .map_err(|err| format!("{idx}: {err}"))
                .unwrap()
        })
        .collect()
}

pub fn part1() -> String {
    let acc = parse().iter().fold(2026, |acc, step| step.exec(acc));

    format!("{acc}")
}

pub fn part2() -> String { format!("{}", count_ids(&parse(), 2026)) }

fn count_ids(steps: &[Step], target: isize) -> isize {
    let mut segments = vec![(MIN_ID, 1), (MAX_ID + 1, 0)];
    // Änderungen der Anzahl: (Position, Differenz)
    let mut events = Vec::new();

    for step in steps {
        events.clear();

        for pair in segments.windows(2) {
            let ((lo, count), (end, _)) = (pair[0], pair[1]);
            if count == 0 {
                continue;
            }

            // ändert sich höchstens einmal innerhalb des Segments
            let cut = step.cut().filter(|&c| lo < c && c < end);
            let parts = match cut {
                Some(c) => [(lo, c), (c, end)],
                None => [(lo, end), (end, end)],
            };

            for (from, to) in parts {
                if from == to {
                    continue;
                }

                let (from, to) = if step.active(from) {
                    let (x, y) = (step.exec(from), step.exec(to - 1));
                    (x.min(y), x.max(y) + 1)
                } else {
                    (from, to)
                };

                events.push((from, count));
                events.push((to, -count));
            }
        }

        events.sort_unstable_by_key(|&(pos, _)| pos);

        segments.clear();
        let mut count = 0;
        for group in events.chunk_by(|a, b| a.0 == b.0) {
            count += group.iter().map(|&(_, diff)| diff).sum::<isize>();
            if segments.last().is_none_or(|&(_, last)| last != count) {
                segments.push((group[0].0, count));
            }
        }
    }

    let idx = segments.partition_point(|&(start, _)| start <= target);
    if idx == 0 { 0 } else { segments[idx - 1].1 }
}

impl Val {
    fn get(self, acc: isize) -> isize {
        match self {
            Self::Acc => acc,
            Self::Num(num) => num,
        }
    }
}

impl Step {
    fn exec(&self, acc: isize) -> isize {
        match self.condition {
            Some((a, cmp, b)) if !cmp(&a.get(acc), &b.get(acc)) => acc,
            _ => (self.op)(self.a.get(acc), self.b.get(acc)),
        }
    }

    fn active(&self, acc: isize) -> bool {
        self.condition
            .is_none_or(|(a, cmp, b)| cmp(&a.get(acc), &b.get(acc)))
    }

    fn cut(&self) -> Option<isize> {
        let (a, _, b) = self.condition?;
        match (a, b) {
            (Val::Acc, Val::Num(n)) => Some(if self.active(n - 1) { n } else { n + 1 }),
            (Val::Num(n), Val::Acc) => Some(if self.active(n - 1) { n } else { n + 1 }),
            (Val::Num(_), Val::Num(_)) | (Val::Acc, Val::Acc) => None,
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

impl FromStr for Step {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens = s.split_whitespace().collect::<Vec<_>>();

        let ["acc", "=", a, op, b, rest @ ..] = tokens.as_slice() else {
            return Err("Ungültige Zeile".to_string());
        };

        let op = match *op {
            "+" => isize::wrapping_add,
            "-" => isize::wrapping_sub,
            _ => return Err(format!("Unbekannter operator '{op}'")),
        };

        let condition = match rest {
            [] => None,
            ["if", a, cmp, b] => {
                let cmp = match *cmp {
                    "<" => isize::lt,
                    ">" => isize::gt,
                    _ => return Err(format!("Unbekannter Vergleich '{cmp}'")),
                };

                Some((Val::from_str(a)?, cmp, Val::from_str(b)?))
            },
            _ => return Err("Ungültige Bedingung".to_string()),
        };

        let (a, b) = (Val::from_str(a)?, Val::from_str(b)?);
        if matches!(a, Val::Acc) == matches!(b, Val::Acc) {
            return Err("`acc` muss genau einmal als Operand vorkommen".to_string());
        }

        Ok(Self {
            a,
            op,
            b,
            condition,
        })
    }
}
