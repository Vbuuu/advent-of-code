use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque, hash_map},
    fs, iter,
};

const INFINITE: u64 = u64::MAX / 4; // /4 to not overflow

const DIRECTIONS: [Direction; 4] = [
    Direction::Left,
    Direction::Right,
    Direction::Above,
    Direction::Below,
];

type Matrix = [[u64; 4]; 4];

enum Direction {
    Left,
    Right,
    Above,
    Below,
}

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn neighbour(direction: Direction, origin: (usize, usize)) -> Option<(usize, usize)> {
    match direction {
        Direction::Above => origin.0.checked_sub(1).map(|new_y| (new_y, origin.1)),
        Direction::Below => Some((origin.0 + 1, origin.1)),
        Direction::Left => origin.1.checked_sub(1).map(|new_x| (origin.0, new_x)),
        Direction::Right => Some((origin.0, origin.1 + 1)),
    }
}

fn inner_mundane(room: &[Vec<char>]) -> Matrix {
    let length = room.len();
    let half_len = length / 2;
    let doors = [
        (half_len, 0),
        (half_len, length - 1),
        (0, half_len),
        (length - 1, half_len),
    ];

    let mut table = [[INFINITE; 4]; 4];

    for (from, start) in doors.iter().enumerate() {
        let mut queue = VecDeque::from([(*start, 0u64)]);
        let mut known = HashMap::from([(*start, 0u64)]);

        while let Some((pos, steps)) = queue.pop_front() {
            DIRECTIONS
                .into_iter()
                .filter_map(|direction| neighbour(direction, pos))
                .filter(|(y, x)| matches!(room.get(*y).and_then(|row| row.get(*x)), Some('.')))
                .for_each(|next| {
                    if let hash_map::Entry::Vacant(entry) = known.entry(next) {
                        entry.insert(steps + 1);
                        queue.push_back((next, steps + 1));
                    }
                });
        }

        for (to, door) in doors.iter().enumerate() {
            if let Some(steps) = known.get(door) {
                table[from][to] = *steps;
            }
        }
    }

    table
}

fn expand(template: &[Vec<char>], sub: &HashMap<char, Matrix>) -> Matrix {
    let length = template.len();
    let half_len = length / 2;
    let id = |r: usize, c: usize, d: usize| (r * length + c) * 4 + d;
    let doors = [
        (half_len, 0, 0),
        (half_len, length - 1, 1),
        (0, half_len, 2),
        (length - 1, half_len, 3),
    ];

    let mut table = [[INFINITE; 4]; 4];

    for (from, start) in doors.iter().enumerate() {
        let mut distances = vec![INFINITE; length * length * 4];
        let mut heap = BinaryHeap::from([Reverse((0u64, *start))]);

        distances[id(start.0, start.1, start.2)] = 0;

        while let Some(Reverse((steps, (row, col, distance)))) = heap.pop() {
            if steps > distances[id(row, col, distance)] {
                continue;
            }

            let mut push = |row: usize, col: usize, distance: usize, cost: u64| {
                if cost >= INFINITE {
                    return;
                }
                let next = steps + cost;

                if next < distances[id(row, col, distance)] {
                    distances[id(row, col, distance)] = next;
                    heap.push(Reverse((next, (row, col, distance))));
                }
            };

            let inner = &sub[&template[row][col]];
            for (other, cost) in inner[distance].iter().enumerate() {
                push(row, col, other, *cost);
            }

            match distance {
                0 if col > 0 => push(row, col - 1, 1, 1),
                1 if col + 1 < length => push(row, col + 1, 0, 1),
                2 if row > 0 => push(row - 1, col, 3, 1),
                3 if row + 1 < length => push(row + 1, col, 2, 1),
                _ => {},
            }
        }

        for (to, (row, col, distance)) in doors.iter().enumerate() {
            table[from][to] = distances[id(*row, *col, *distance)];
        }
    }

    table
}

pub fn part1() -> String {
    let input = read();
    let mut rooms = HashMap::new();
    let mut lines = input.lines().peekable();

    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("Room \"") {
            let name = rest.chars().next().unwrap();

            while lines.next_if(|line| line.trim().is_empty()).is_some() {}

            let template = iter::from_fn(|| lines.next_if(|line| !line.trim().is_empty()))
                .map(|line| line.chars().collect())
                .collect::<Vec<Vec<_>>>();

            while lines.next_if(|line| line.trim().is_empty()).is_some() {}

            let mundane = iter::from_fn(|| lines.next_if(|line| !line.trim().is_empty()))
                .map(|line| line.chars().collect())
                .collect::<Vec<Vec<_>>>();

            rooms.insert(name, (template, mundane));
        }
    }

    let mut current = rooms
        .iter()
        .map(|(name, (_, mundane))| (*name, inner_mundane(mundane)))
        .collect::<HashMap<_, _>>();

    for _ in 1..=9 {
        current = rooms
            .iter()
            .map(|(name, (template, _))| (*name, expand(template, &current)))
            .collect();
    }

    format!("{steps}", steps = current[&'T'][0][1])
}

pub fn part2() -> String { unimplemented!("gibt es nicht") }
