use std::fs;

#[derive(Debug)]
struct Coord {
    x: isize,
    y: isize,
}

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

pub fn part1() -> String {
    let input = read();

    let mut trees = Vec::new();

    for (line_idx, line) in input.lines().enumerate() {
        for (cell_idx, cel) in line.bytes().enumerate() {
            if cel == b'#' {
                trees.push(Coord {
                    x: cell_idx as isize,
                    y: line_idx as isize,
                });
            }
        }
    }

    let mut count = 0;

    // nur nach rechts und unten scannen, damit nicht doppelt gezählt wird
    for origin in trees.iter() {
        let right_of_origin = trees
            .iter()
            .filter(|tree| tree.y == origin.y && tree.x > origin.x)
            .collect::<Vec<_>>();

        if right_of_origin.is_empty() {
            continue;
        }

        for right_of in right_of_origin {
            let delta = right_of.x - origin.x;

            let bottom_of_origin = trees
                .iter()
                .filter(|tree| tree.y - origin.y == delta && origin.x == tree.x)
                .collect::<Vec<_>>();

            for bottom_of in bottom_of_origin {
                if trees
                    .iter()
                    .any(|tree| tree.y == bottom_of.y && tree.x == right_of.x)
                {
                    count += 1;
                }
            }
        }
    }

    format!("{count}")
}

pub fn part2() -> String {
    let _input = read();

    todo!()
}
