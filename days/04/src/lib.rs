use std::{collections::HashSet, fs};

fn read() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn get_min_instructions(line: &str, unique: HashSet<u8>) -> usize {
    let mut min_instructions = if line.bytes().all(|code| code != b'?') {
        1
    } else {
        unique.len()
    };

    while min_instructions <= line.len() {
        let line = line.as_bytes();
        let mut pattern = line[..min_instructions].to_vec();

        if line[min_instructions..]
            .iter()
            .zip((0..min_instructions).cycle())
            .all(|(code, idx)| {
                if pattern[idx] == b'?' {
                    pattern[idx] = *code;
                }

                *code == b'?' || pattern[idx] == *code
            })
        {
            break;
        }

        min_instructions += 1;
    }

    min_instructions
}

pub fn part1() -> String {
    let input = read();
    let mut instructions = 0;

    // minimale länge der anweisung = anzahl unterschiedlicher codes
    for line in input.lines() {
        let unique = line
            .bytes()
            .filter(|code| *code != b'?')
            .collect::<HashSet<_>>();

        // entweder ????, b?b?, b???
        if unique.len() <= 1 {
            instructions += 1;
            continue;
        }

        instructions += get_min_instructions(line, unique);
    }

    format!("{instructions}")
}

pub fn part2() -> String {
    let input = read().split_whitespace().collect::<String>();

    let unique = input
        .bytes()
        .filter(|code| *code != b'?')
        .collect::<HashSet<_>>();

    let instructions = get_min_instructions(&input, unique);

    format!("{instructions}")
}
