use std::fs;

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn parse(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();

    let Some(seed) = lines.next().and_then(|seed| seed.strip_prefix("Seed: ")) else {
        panic!("Konnte seed nicht parsen");
    };

    let Some(start) = lines
        .next()
        .and_then(|start| start.strip_prefix("Password start: "))
        .and_then(|start| start.parse::<usize>().ok())
    else {
        panic!("Konnte start nicht parsen");
    };

    let Some(length) = lines
        .next()
        .and_then(|length| length.strip_prefix("Password length: "))
        .and_then(|length| length.parse::<usize>().ok())
    else {
        panic!("Konnte length nicht parsen");
    };

    (seed, start, length)
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut buffer = String::new();

    for pos in start - 1..start - 1 + length {
        buffer.push(char_at(seed, pos));
    }

    buffer
}

fn char_at(seed: &str, mut pos: usize) -> char {
    let n = seed.len();

    while pos >= n {
        let offset = pos - n;
        let i = ((8 * offset + 1).isqrt() - 1) / 2;
        let k = offset - i * (i + 1) / 2;

        pos = 2 * i - k;
    }

    seed.as_bytes()[pos] as char
}

pub fn part1() -> String {
    let input = read();
    let (seed, start, length) = parse(&input);

    generate_password(seed, start, length)
}

pub fn part2() -> String {
    let input = read();
    let (seed, start, length) = parse(&input);
    let start = start + 100_000_000_000_000;

    generate_password(seed, start, length)
}
