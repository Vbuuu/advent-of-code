use std::{cmp::Reverse, collections::HashMap, fs};

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn collect_all_duplicates() -> Vec<(u32, u8)> {
    let input = read();

    let mut duplicates = HashMap::<u32, u8>::new();

    input
        .lines()
        .map(|line| line.parse::<u32>().expect("Jede Zeile ist eine Zahl"))
        .for_each(|id| {
            *duplicates.entry(id).or_insert(0) += 1;
        });

    duplicates.into_iter().collect()
}

pub fn part1() -> String {
    let mut by_count = collect_all_duplicates();
    by_count.sort_by_key(|(_, count)| Reverse(*count));

    let result = by_count
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product::<u32>();

    format!("{result}",)
}

pub fn part2() -> String {
    let mut by_count = collect_all_duplicates();
    by_count.sort_by_key(|(_, count)| *count);

    let result = by_count
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .product::<u32>();

    format!("{result}",)
}
