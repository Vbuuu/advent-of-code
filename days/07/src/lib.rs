use std::{collections::HashMap, fs};

type Coord = (i64, i64);

#[derive(Debug)]
enum Statement<'a> {
    At(i64, i64),
    Offset(i64, i64, &'a str),
    Between(&'a str, &'a str),
}

struct Equation<'a> {
    factors: HashMap<&'a str, f64>,
    x: f64,
    y: f64,
}

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn parse(input: &str) -> Vec<(&str, Statement<'_>)> {
    let mut statements = Vec::new();

    input.lines().for_each(|line| {
        let (left, right) = line.split_once("is").expect("Jede Zeile ein Statement");
        let name = left.trim();

        statements.push((name, Statement::try_from(right).unwrap()));
    });

    statements
}

fn parse_coord(coord: &str) -> Option<Coord> {
    let (str_x, str_y) = coord.split_once(",")?;

    Some((str_x.parse().ok()?, str_y.parse().ok()?))
}

fn solve(name: &str) -> String {
    let input = read();
    let statements = parse(&input);
    let mut pivots = HashMap::new();

    for (target, statement) in statements {
        // Gleichung bauen
        let mut factors = HashMap::new();

        let (x, y) = match statement {
            Statement::At(x, y) => {
                *factors.entry(target).or_default() += 1.0;

                (x as f64, y as f64)
            },
            Statement::Offset(dx, dy, origin) => {
                *factors.entry(target).or_default() += 1.0;
                *factors.entry(origin).or_default() -= 1.0;

                (dx as f64, dy as f64)
            },
            Statement::Between(start, end) => {
                *factors.entry(target).or_default() += 2.0;
                *factors.entry(start).or_default() -= 1.0;
                *factors.entry(end).or_default() -= 1.0;

                (0.0, 0.0)
            },
        };

        let mut equation = Equation { factors, x, y };

        // All nicht bekannten Leitelemente ausrechnen
        for (pivot_name, pivot_eqation) in &pivots {
            if let Some(factor) = equation.factors.get(pivot_name) {
                equation.sub(pivot_eqation, *factor);
            }
        }

        // Neuen Leitelement wählen
        let Some(&new_pivot) = equation.factors.keys().next() else {
            continue;
        };

        equation.normalize(new_pivot);

        // ihn aus den alten Leitelement Gleichungen herausrechnen
        for old in pivots.values_mut() {
            if let Some(factor) = old.factors.get(new_pivot) {
                old.sub(&equation, *factor);
            }
        }

        // in pivots einfügen
        pivots.insert(new_pivot, equation);
    }

    let equation = &pivots[name];

    format!(
        "{x},{y}",
        x = equation.x.round() as i64,
        y = equation.y.round() as i64
    )
}

pub fn part1() -> String { solve("SHOVEL") }

pub fn part2() -> String { solve("X") }

impl<'a> TryFrom<&'a str> for Statement<'a> {
    type Error = String;

    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        match s.trim() {
            // at 10606,13707
            right
                if let Some(stripped) = right.strip_prefix("at ")
                    && let Some((x, y)) = parse_coord(stripped) =>
            {
                Ok(Self::At(x, y))
            },
            // +17,-161 from A
            right
                if let Some((offset, origin)) = right.split_once(" from ")
                    && let Some((x, y)) = parse_coord(offset) =>
            {
                Ok(Self::Offset(x, y, origin))
            },
            // between E and B
            right
                if let Some(stripped) = right.strip_prefix("between ")
                    && let Some((start, end)) = stripped.split_once(" and ") =>
            {
                Ok(Self::Between(start, end))
            },
            _ => Err(format!(
                "Fehlerhafter input. '{s}' ist kein valides statement"
            )),
        }
    }
}

impl Equation<'_> {
    fn sub(&mut self, other: &Self, factor: f64) {
        other.factors.iter().for_each(|(name, val)| {
            *self.factors.entry(name).or_default() -= factor * val;
        });

        self.x = factor.mul_add(-other.x, self.x);
        self.y = factor.mul_add(-other.y, self.y);

        self.factors.retain(|_, val| val.abs() > 1e-9);
    }

    fn normalize(&mut self, pivot: &str) {
        let factor = self.factors[pivot];

        self.factors.values_mut().for_each(|val| *val /= factor);
        self.x /= factor;
        self.y /= factor;
    }
}
