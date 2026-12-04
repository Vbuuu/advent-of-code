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

fn parsed() -> Vec<Coord> {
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

    trees
}

pub fn part1() -> String {
    let trees = parsed();
    let mut count = 0;

    // nur nach rechts und unten scannen, damit nicht doppelt gezählt wird
    for origin in trees.iter() {
        let right_of_origin = trees
            .iter()
            .filter(|tree| tree.y == origin.y && tree.x > origin.x);

        for right_of in right_of_origin {
            let delta = right_of.x - origin.x;

            let bottom_of_origin = trees
                .iter()
                .filter(|tree| tree.y - origin.y == delta && origin.x == tree.x);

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
    let trees = parsed();
    let mut count = 0;

    // ganze line scannen, wenn gefunden ist die nächste Ecke rechts (unten) finden, und davon den richtungsvektor.
    for origin in trees.iter() {
        let bottom_right_of_origin = trees
            .iter()
            .filter(|tree| tree.x > origin.x && tree.y >= origin.y);

        for point_b in bottom_right_of_origin {
            let vec = Coord {
                x: point_b.x - origin.x,
                y: point_b.y - origin.y,
            };

            // den dann um -90 grad drehen und von der ersten ecke aus gehen und gucken ob da auch ein baum ist.
            let rot_vec = Coord {
                x: -vec.y,
                y: vec.x,
            };

            if !trees
                .iter()
                .any(|tree| origin.x + rot_vec.x == tree.x && origin.y + rot_vec.y == tree.y)
            {
                continue;
            }

            if trees
                .iter()
                .any(|tree| point_b.x + rot_vec.x == tree.x && point_b.y + rot_vec.y == tree.y)
            {
                count += 1;
            }
        }
    }

    format!("{count}")
}
