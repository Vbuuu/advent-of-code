// https://de.wikipedia.org/wiki/Breitensuche

use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

type Queue = HashSet<usize>;
type Graph = HashMap<usize, Vec<usize>>;

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn insert_connections(queue: &mut Queue, graph: &Graph) {
    let mut to_add = Vec::<usize>::new();

    queue
        .iter()
        .for_each(|point| to_add.extend(graph.get(point).unwrap()));
    queue.extend(to_add);
}

fn find_same(first: &Queue, second: &Queue, third: &Queue, fourth: &Queue) -> Option<usize> {
    first.iter().find_map(|point| {
        (second.get(point).is_some() && third.get(point).is_some() && fourth.get(point).is_some())
            .then_some(*point)
    })
}

fn parse() -> Graph {
    let input = read();
    let mut graph = HashMap::<usize, Vec<usize>>::new();
    input.lines().for_each(|line| {
        let (left, right) = line
            .split_once('-')
            .expect("Jede Zeile hat eine verbindung");

        let a = left.parse::<usize>().unwrap();

        right.split(',').for_each(|string| {
            let b = string.parse::<usize>().unwrap();

            graph.entry(a).or_default().push(b);
            graph.entry(b).or_default().push(a);
        });
    });

    graph
}

fn corners(graph: &Graph) -> Vec<usize> {
    let corners = graph
        .iter()
        .filter_map(|(point, conn)| (conn.len() == 2).then_some(*point))
        .collect::<Vec<_>>();

    if corners.len() != 4 {
        panic!("HUH?! keine vier ecken gefunden");
    }

    corners
}

fn distance(start: usize, graph: &Graph) -> HashMap<usize, i64> {
    let mut distance = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(point) = queue.pop_front() {
        let next_dist = distance[&point] + 1;

        for &next in &graph[&point] {
            distance.entry(next).or_insert_with(|| {
                queue.push_back(next);
                next_dist
            });
        }
    }

    distance
}

pub fn part1() -> String {
    let graph = parse();
    let corners = corners(&graph);

    let mut first_queue = HashSet::from([corners[0]]);
    let mut second_queue = HashSet::from([corners[1]]);
    let mut third_queue = HashSet::from([corners[2]]);
    let mut fourth_queue = HashSet::from([corners[3]]);

    loop {
        if let Some(same) = find_same(&first_queue, &second_queue, &third_queue, &fourth_queue) {
            return format!("{same}");
        }

        insert_connections(&mut first_queue, &graph);
        insert_connections(&mut second_queue, &graph);
        insert_connections(&mut third_queue, &graph);
        insert_connections(&mut fourth_queue, &graph);
    }
}

pub fn part2() -> String {
    let graph = parse();
    let corners = corners(&graph);

    // erst ein grid von A nach B aufbauen
    let a = corners[0];
    let dist_a = distance(a, &graph);

    let side = corners[1..]
        .iter()
        .map(|corner| dist_a[corner])
        .min()
        .unwrap();

    let b = *corners[1..]
        .iter()
        .find(|corner| dist_a[corner] == side)
        .unwrap();
    let dist_b = distance(b, &graph);

    // Licht (x, y)
    // d_a = x + y
    // d_b = (side - x) + y
    let pos = |id: usize| {
        let (d_a, d_b) = (dist_a[&id], dist_b[&id]);
        (((side + d_a - d_b) / 2), ((d_a + d_b - side) / 2))
    };

    for swap in [false, true] {
        for swap_x in [-1, 1] {
            for swap_y in [-1, 1] {
                let rotate = |(x, y): (i64, i64)| {
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    (swap_x * x, swap_y * y)
                };

                let (dx, dy) = {
                    let (rx, ry) = rotate(pos(1));

                    (47 - rx, 30 - ry)
                };

                let place = |id: usize| {
                    let (x, y) = rotate(pos(id));
                    (x + dx, y + dy)
                };

                // aus der Aufgabenstellung
                if place(2) == (29, 59) && place(3) == (56, 35) {
                    let (x, y) = place(2026);
                    return format!("{x},{y}");
                }
            }
        }
    }

    unreachable!("keine Ausrichtung passt")
}
