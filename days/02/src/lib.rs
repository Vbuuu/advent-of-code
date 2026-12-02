#![feature(string_into_chars)]

use std::{cmp::Ordering, collections::HashMap, fs, iter::from_fn};

const MAX_DST: i32 = 6;

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn waypoint_goal(code: &char) -> i32 {
    match code {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Falscher Input, char '{code}' ist nicht erlaubt."),
    }
}

fn distance(current: i32, goal: i32) -> i32 {
    match current.cmp(&goal) {
        Ordering::Equal => MAX_DST,
        Ordering::Greater => MAX_DST + (goal - current),
        Ordering::Less => goal - current,
    }
}

fn walk_waypoints(chars: impl Iterator<Item = char>) -> i32 {
    let mut current = 1;
    let mut steps = 0;

    for code in chars {
        let goal = waypoint_goal(&code);

        steps += distance(current, goal);

        current = goal;
    }

    steps
}

pub fn part1() -> String {
    let input = read().into_chars();

    format!("{steps}", steps = walk_waypoints(input))
}

pub fn part2() -> String {
    let input = read().into_chars();

    let mut duplicates = HashMap::<char, usize>::new();
    input.for_each(|char| {
        *duplicates.entry(char).or_insert(0) += 1;
    });

    let mut current = 1;
    let new_ordering = from_fn(move || {
        let (&code, count) = duplicates
            .iter_mut()
            .filter(|(_, count)| **count > 0)
            .max_by_key(|(code, _)| distance(current, waypoint_goal(code)))?;

        *count -= 1;
        current = waypoint_goal(&code);

        Some(code)
    });

    format!("{steps}", steps = walk_waypoints(new_ordering))
}
