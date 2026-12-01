use std::fs;

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn part1() -> String {
    let input = read();

    todo!()
}

pub fn part2() -> String {
    let input = read();

    todo!()
}
