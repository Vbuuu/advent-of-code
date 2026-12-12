use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs,
};

const DIRECTIONS: [Direction; 4] = [
    Direction::Above,
    Direction::Below,
    Direction::Left,
    Direction::Right,
];

#[derive(Debug, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Shelter,
}

#[derive(Debug)]
enum Direction {
    Above,
    Below,
    Right,
    Left,
}

type Fields = Vec<Vec<Vec<Tile>>>;

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn parse() -> (Fields, HashMap<usize, Vec<(usize, usize)>>) {
    let input = read();
    let mut robots = HashMap::new();
    let fields = input
        .split("\n\n")
        .enumerate()
        .map(|(idx, field)| {
            field
                .lines()
                .enumerate()
                .map(|(y, row)| {
                    row.chars()
                        .enumerate()
                        .map(|(x, char)| match char {
                            '@' => {
                                robots.entry(idx).or_insert(vec![]).push((y, x));
                                Tile::Path
                            },
                            '.' => Tile::Path,
                            '#' => Tile::Crystal,
                            'S' => Tile::Shelter,
                            char => panic!("Invalides symbol '{char}'"),
                        })
                        .collect()
                })
                .collect()
        })
        .collect();

    (fields, robots)
}

fn neighbour(direction: &Direction, origin: (usize, usize)) -> Option<(usize, usize)> {
    match direction {
        Direction::Above => origin.0.checked_sub(1).map(|new_y| (new_y, origin.1)),
        Direction::Below => Some((origin.0 + 1, origin.1)),
        Direction::Left => origin.1.checked_sub(1).map(|new_x| (origin.0, new_x)),
        Direction::Right => Some((origin.0, origin.1 + 1)),
    }
}

fn shelter_distance(start: (usize, usize), field: &[Vec<Tile>]) -> usize {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut known = HashSet::from([start]);

    while let Some((pos, steps)) = queue.pop_front() {
        if field[pos.0][pos.1] == Tile::Shelter {
            return steps;
        }

        DIRECTIONS
            .into_iter()
            .filter_map(|direction| neighbour(&direction, pos))
            .filter(|&(y, x)| {
                matches!(
                    field.get(y).and_then(|row| row.get(x)),
                    Some(Tile::Path | Tile::Shelter)
                )
            })
            .for_each(|next| {
                if known.insert(next) {
                    queue.push_back((next, steps + 1));
                }
            });
    }

    panic!("Keine Lösung gefunden :(")
}

// https://de.wikipedia.org/wiki/A*-Algorithmus
fn broadcast_distance(starts: &[(usize, usize)], field: &[Vec<Tile>]) -> usize {
    let mut cache = HashMap::new();
    let mut estimate = |state: &[(usize, usize)]| {
        state
            .iter()
            .map(|pos| {
                *cache
                    .entry(*pos)
                    .or_insert_with(|| shelter_distance(*pos, field))
            })
            .max()
            .unwrap_or(0)
    };

    let mut best = HashMap::from([(starts.to_vec(), 0)]);
    let mut queue = BinaryHeap::from([(Reverse(estimate(starts)), 0, starts.to_vec())]);

    while let Some((_, steps, state)) = queue.pop() {
        if steps > best[&state] {
            continue;
        }
        if estimate(&state) == 0 {
            return steps;
        }

        DIRECTIONS.iter().for_each(|direction| {
            let next = step(&state, direction, field);
            let next_steps = steps + 1;
            if best.get(&next).is_none_or(|prev| &next_steps < prev) {
                best.insert(next.clone(), next_steps);
                queue.push((Reverse(next_steps + estimate(&next)), next_steps, next));
            }
        });
    }

    panic!("Keine Lösung gefunden :(")
}

fn step(
    robots: &[(usize, usize)],
    direction: &Direction,
    field: &[Vec<Tile>],
) -> Vec<(usize, usize)> {
    robots
        .iter()
        .map(|pos| {
            neighbour(direction, *pos)
                .filter(|&(y, x)| {
                    matches!(
                        field.get(y).and_then(|row| row.get(x)),
                        Some(Tile::Path | Tile::Shelter)
                    )
                })
                .unwrap_or(*pos)
        })
        .collect()
}

pub fn part1() -> String {
    let (fields, robots) = parse();
    let mut total = 1;

    for (idx, field) in fields.iter().enumerate() {
        let sum = robots[&idx]
            .iter()
            .map(|start| shelter_distance(*start, field))
            .sum::<usize>();

        total *= sum
    }

    format!("{total}")
}

pub fn part2() -> String {
    let (fields, robots) = parse();
    let mut total = 1;

    for (idx, field) in fields.iter().enumerate() {
        let steps = broadcast_distance(&robots[&idx], field);

        total *= steps
    }

    format!("{total}")
}
