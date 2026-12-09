use std::{collections::HashSet, fmt, fs};

const DIRECTIONS: [Direction; 4] = [
    Direction::Above,
    Direction::Below,
    Direction::Left,
    Direction::Right,
];
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    DamagedTrace,
    VertTrace,
    HorizTrace,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Above,
    Below,
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Maybe,
    No,
    Must,
}

#[derive(Clone, Copy)]
struct PossibleTile {
    up: Edge,
    down: Edge,
    left: Edge,
    right: Edge,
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

fn step(direction: Direction, origin: (usize, usize), matrix: &[Vec<Tile>]) -> Edge {
    let Some(to_check) = neighbour(direction, origin).and_then(|(y, x)| matrix.get(y)?.get(x))
    else {
        return Edge::No;
    };

    match (to_check, direction) {
        (Tile::DamagedTrace, _) => Edge::Maybe,
        (Tile::Obstruction, _)
        | (Tile::AboveLeft, Direction::Left | Direction::Above)
        | (Tile::AboveRight, Direction::Right | Direction::Above)
        | (Tile::BelowLeft, Direction::Left | Direction::Below)
        | (Tile::BelowRight, Direction::Right | Direction::Below)
        | (Tile::VertTrace, Direction::Left | Direction::Right)
        | (Tile::HorizTrace, Direction::Above | Direction::Below) => Edge::No,
        _ => Edge::Must,
    }
}

fn presolve() -> Vec<Vec<Tile>> {
    let input = read();

    let mut matrix = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|char| Tile::try_from(char).unwrap())
                .collect()
        })
        .collect::<Vec<Vec<_>>>();

    loop {
        let mut to_add = Vec::new();

        for (y, row) in matrix.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if tile != &Tile::DamagedTrace {
                    continue;
                }

                let neighbours = [
                    (Direction::Above, step(Direction::Above, (y, x), &matrix)),
                    (Direction::Below, step(Direction::Below, (y, x), &matrix)),
                    (Direction::Left, step(Direction::Left, (y, x), &matrix)),
                    (Direction::Right, step(Direction::Right, (y, x), &matrix)),
                ];

                let open = neighbours
                    .iter()
                    .filter_map(|(direction, neighbour)| {
                        (neighbour != &Edge::No).then_some(*direction)
                    })
                    .collect::<Vec<_>>();

                let must = neighbours
                    .iter()
                    .filter_map(|(direction, neighbour)| {
                        (neighbour == &Edge::Must).then_some(*direction)
                    })
                    .collect::<Vec<_>>();

                to_add.push((
                    (y, x),
                    (match (must.as_slice(), open.as_slice()) {
                        ([a, b], _) | (_, [a, b]) => Tile::from((*a, *b)),
                        _ => {
                            continue;
                        },
                    }),
                ));
            }
        }

        if to_add.is_empty() {
            break;
        }

        to_add
            .into_iter()
            .for_each(|((y, x), tile)| matrix[y][x] = tile);
    }

    matrix
}

fn set_edge(
    edge: Edge,
    direction: Direction,
    pos: (usize, usize),
    matrix: &mut [Vec<PossibleTile>],
) -> Result<bool, ()> {
    match (matrix[pos.0][pos.1].get(direction), edge) {
        (Edge::Maybe, _) => {},
        (Edge::Must, Edge::Must) | (Edge::No, Edge::No) => return Ok(false),
        _ => return Err(()),
    }

    matrix[pos.0][pos.1].set(direction, edge);

    if let Some(tile) = neighbour(direction, pos).and_then(|(y, x)| matrix.get_mut(y)?.get_mut(x)) {
        tile.set(direction.opposite(), edge);
    }

    Ok(true)
}

fn build_possible(tiles: &[Vec<Tile>]) -> Result<Vec<Vec<PossibleTile>>, ()> {
    let mut matrix = tiles
        .iter()
        .map(|row| {
            row.iter()
                .map(|_| PossibleTile::from(Tile::DamagedTrace))
                .collect()
        })
        .collect::<Vec<Vec<PossibleTile>>>();

    for (y, row) in tiles.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let preferred = PossibleTile::from(*tile);

            for direction in DIRECTIONS {
                let mut edge = preferred.get(direction);

                let still_inside = neighbour(direction, (y, x))
                    .is_some_and(|(ny, nx)| ny < tiles.len() && nx < row.len());

                if !still_inside {
                    if edge == &Edge::Must {
                        return Err(());
                    }

                    edge = &Edge::No;
                }

                if edge != &Edge::Maybe {
                    set_edge(*edge, direction, (y, x), &mut matrix)?;
                }
            }
        }
    }

    Ok(matrix)
}

fn propagate(
    original: &[Vec<Tile>],
    matrix: &mut [Vec<PossibleTile>],
    mut start: Vec<(usize, usize)>,
) -> Result<Vec<(usize, usize)>, ()> {
    let mut changed = Vec::new();

    while let Some((y, x)) = start.pop() {
        if original[y][x] == Tile::Obstruction {
            continue;
        }

        let tile = matrix[y][x];
        let must_count = tile.musts().count();
        let maybe_count = DIRECTIONS
            .into_iter()
            .filter(|direction| tile.get(*direction) == &Edge::Maybe)
            .count();

        if must_count > 2 || must_count + maybe_count < 2 {
            return Err(());
        }

        let target = if must_count == 2 {
            Edge::No
        } else if must_count + maybe_count == 2 {
            Edge::Must
        } else {
            continue;
        };

        for direction in DIRECTIONS {
            if tile.get(direction) != &Edge::Maybe {
                continue;
            }

            if set_edge(target, direction, (y, x), matrix)? {
                start.push((y, x));
                start.extend(neighbour(direction, (y, x)));

                if target == Edge::Must {
                    changed.push((y, x));
                    changed.extend(neighbour(direction, (y, x)));
                }
            }
        }
    }

    Ok(changed)
}

fn print_cost(matrix: &[Vec<Tile>]) -> usize {
    let mut total = 0;
    for (y, row) in matrix.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if matches!(tile, Tile::DamagedTrace | Tile::Obstruction) {
                continue;
            }

            total += (1 + y + 1000 * x) * tile.base_cost();
        }
    }

    total
}

fn find_maybe(matrix: &[Vec<PossibleTile>]) -> Option<((usize, usize), Direction)> {
    matrix.iter().enumerate().find_map(|(y, row)| {
        row.iter().enumerate().find_map(|(x, tile)| {
            DIRECTIONS
                .into_iter()
                .find(|direction| tile.get(*direction) == &Edge::Maybe)
                .map(|direction| ((y, x), direction))
        })
    })
}

fn verify(matrix: &[Vec<PossibleTile>], original: &[Vec<Tile>]) -> bool {
    let Some(start) = original.iter().enumerate().find_map(|(y, row)| {
        row.iter()
            .enumerate()
            .find_map(|(x, tile)| (tile != &Tile::Obstruction).then_some((y, x)))
    }) else {
        return false;
    };

    let mut pos = start;
    let Some(mut prev_direction) = DIRECTIONS
        .into_iter()
        .find(|direction| matrix[start.0][start.1].get(*direction) == &Edge::Must)
    else {
        return false;
    };

    let total_tiles = original
        .iter()
        .map(|row| {
            row.iter()
                .filter(|tile| tile != &&Tile::Obstruction)
                .count()
        })
        .sum::<usize>();

    let mut steps = 0;
    loop {
        if steps > total_tiles {
            return false;
        }

        pos = neighbour(prev_direction, pos).unwrap();

        steps += 1;

        if pos == start {
            return steps == total_tiles;
        }

        let Some(new_dir) = DIRECTIONS
            .into_iter()
            .filter(|direction| matrix[pos.0][pos.1].get(*direction) == &Edge::Must)
            .find(|direction| direction.opposite() != prev_direction)
        else {
            return false;
        };

        prev_direction = new_dir;
    }
}

fn search(
    matrix: Vec<Vec<PossibleTile>>,
    original: &[Vec<Tile>],
    total_tiles: usize,
) -> Option<Vec<Vec<PossibleTile>>> {
    let Some((pos, direction)) = find_maybe(&matrix) else {
        return verify(&matrix, original).then_some(matrix);
    };

    for guess in [Edge::Must, Edge::No] {
        let mut copy = matrix.clone();

        if set_edge(guess, direction, pos, &mut copy).is_err() {
            continue;
        }

        let mut to_verify = vec![pos];
        to_verify.extend(neighbour(direction, pos));

        let Ok(mut changed) = propagate(original, &mut copy, to_verify.clone()) else {
            continue;
        };

        changed.extend(to_verify);

        if has_small_loop(&copy, total_tiles, &changed) {
            continue;
        }

        if let Some(matrix) = search(copy, original, total_tiles) {
            return Some(matrix);
        }
    }

    None
}

fn has_small_loop(
    matrix: &[Vec<PossibleTile>],
    total_tiles: usize,
    starts: &[(usize, usize)],
) -> bool {
    let mut seen = HashSet::new();

    for &start in starts {
        if seen.contains(&start) {
            continue;
        }

        let tile = &matrix[start.0][start.1];
        if tile.musts().count() != 2 {
            continue;
        }

        let mut pos = start;
        let mut direction = tile.musts().next().unwrap();
        let mut length = 0;

        let closed = loop {
            seen.insert(pos);
            let next = neighbour(direction, pos).unwrap();
            length += 1;

            if next == start {
                break true;
            }
            if seen.contains(&next) {
                break false;
            }

            let next_tile = &matrix[next.0][next.1];
            if next_tile.musts().count() != 2 {
                break false;
            }

            direction = next_tile
                .musts()
                .find(|d| d.opposite() != direction)
                .unwrap();
            pos = next;
        };

        if closed && length < total_tiles {
            return true;
        }
    }

    false
}

pub fn part1() -> String {
    let matrix = presolve();

    format!("{cost}", cost = print_cost(&matrix))
}

pub fn part2() -> String {
    let mut matrix = presolve();
    let total_tiles = matrix
        .iter()
        .flatten()
        .filter(|tile| **tile != Tile::Obstruction)
        .count();

    let possible_tile_matrix =
        search(build_possible(&matrix).unwrap(), &matrix, total_tiles).unwrap();

    // possible tiles zurück in tiles
    for (y, row) in possible_tile_matrix.iter().enumerate() {
        for (x, possible_tile) in row.iter().enumerate() {
            if matrix[y][x] == Tile::Obstruction {
                continue;
            }

            let must = DIRECTIONS
                .into_iter()
                .filter(|direction| possible_tile.get(*direction) == &Edge::Must)
                .collect::<Vec<_>>();

            if let [a, b] = must.as_slice() {
                let tile = Tile::from((*a, *b));

                matrix[y][x] = tile;
            }
        }
    }

    format!("{cost}", cost = print_cost(&matrix))
}

impl Tile {
    pub fn base_cost(&self) -> usize {
        match self {
            Self::AboveLeft => 13,
            Self::AboveRight => 11,
            Self::BelowLeft => 7,
            Self::BelowRight => 5,
            Self::HorizTrace => 3,
            Self::VertTrace => 2,
            _ => panic!("{self} hat keine druckzeit"),
        }
    }
}

impl Direction {
    pub fn opposite(&self) -> Self {
        match self {
            Self::Above => Self::Below,
            Self::Below => Self::Above,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

impl PossibleTile {
    pub fn get(&self, direction: Direction) -> &Edge {
        match direction {
            Direction::Above => &self.up,
            Direction::Below => &self.down,
            Direction::Left => &self.left,
            Direction::Right => &self.right,
        }
    }

    pub fn set(&mut self, direction: Direction, edge: Edge) {
        match direction {
            Direction::Above => self.up = edge,
            Direction::Below => self.down = edge,
            Direction::Left => self.left = edge,
            Direction::Right => self.right = edge,
        }
    }

    fn musts(&self) -> impl Iterator<Item = Direction> + '_ {
        DIRECTIONS
            .into_iter()
            .filter(|direction| self.get(*direction) == &Edge::Must)
    }
}

impl From<(Direction, Direction)> for Tile {
    fn from(value: (Direction, Direction)) -> Self {
        match value {
            // Ich weiß, dass man nur eine seite braucht
            (Direction::Above, Direction::Right) | (Direction::Right, Direction::Above) => {
                Self::AboveRight
            },
            (Direction::Above, Direction::Left) | (Direction::Left, Direction::Above) => {
                Self::AboveLeft
            },
            (Direction::Below, Direction::Right) | (Direction::Right, Direction::Below) => {
                Self::BelowRight
            },
            (Direction::Below, Direction::Left) | (Direction::Left, Direction::Below) => {
                Self::BelowLeft
            },
            (Direction::Above, Direction::Below) | (Direction::Below, Direction::Above) => {
                Self::VertTrace
            },
            (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => {
                Self::HorizTrace
            },
            (a, b) => panic!("Invalide richtungen angegeben: ({a:?},{b:?})"),
        }
    }
}

impl From<Tile> for PossibleTile {
    fn from(value: Tile) -> Self {
        match value {
            Tile::AboveLeft => Self {
                up: Edge::Must,
                down: Edge::No,
                left: Edge::Must,
                right: Edge::No,
            },
            Tile::AboveRight => Self {
                up: Edge::Must,
                down: Edge::No,
                left: Edge::No,
                right: Edge::Must,
            },
            Tile::BelowLeft => Self {
                up: Edge::No,
                down: Edge::Must,
                left: Edge::Must,
                right: Edge::No,
            },
            Tile::BelowRight => Self {
                up: Edge::No,
                down: Edge::Must,
                left: Edge::No,
                right: Edge::Must,
            },
            Tile::DamagedTrace => Self {
                up: Edge::Maybe,
                down: Edge::Maybe,
                left: Edge::Maybe,
                right: Edge::Maybe,
            },
            Tile::VertTrace => Self {
                up: Edge::Must,
                down: Edge::Must,
                left: Edge::No,
                right: Edge::No,
            },
            Tile::HorizTrace => Self {
                up: Edge::No,
                down: Edge::No,
                left: Edge::Must,
                right: Edge::Must,
            },
            Tile::Obstruction => Self {
                up: Edge::No,
                down: Edge::No,
                left: Edge::No,
                right: Edge::No,
            },
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '#' => Self::Obstruction,
            '.' => Self::DamagedTrace,
            '|' => Self::VertTrace,
            '-' => Self::HorizTrace,
            'F' => Self::BelowRight,
            '7' => Self::BelowLeft,
            'L' => Self::AboveRight,
            'J' => Self::AboveLeft,
            value => return Err(format!("Invalides Plättchen: '{value}'")),
        })
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AboveLeft => write!(f, "┘"),
            Self::AboveRight => write!(f, "└"),
            Self::BelowLeft => write!(f, "┐"),
            Self::BelowRight => write!(f, "┌"),
            Self::DamagedTrace => write!(f, "."),
            Self::HorizTrace => write!(f, "─"),
            Self::VertTrace => write!(f, "│"),
            Self::Obstruction => write!(f, "#"),
        }
    }
}
