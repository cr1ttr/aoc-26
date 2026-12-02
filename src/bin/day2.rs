use std::collections::HashMap;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let path = std::env::args().nth(1).expect("Expected a path to a puzzle input.");
    
    println!("Day (2) - Part (1): {}", part1(&path)?);
    println!("Day (2) - Part (2): {}", part2(&path)?);

    Ok(())
}

fn part1(path: &str) -> Result<usize> {
    let program = std::fs::read_to_string(path)?;

    let res = program
        .chars()
        .fold(0, |acc, pc| {
            let mut iter = "roygbv"
                .chars()
                .cycle()
                .skip(acc % 6)
                .peekable()
            ;

            let distance = if *iter.peek().unwrap() == pc {
                6
            } else {
                iter.position(|ch| ch == pc).unwrap()
            };

            acc + distance
        })
    ;

    Ok(res)
}

fn part2(path: &str) -> Result<usize> {
    let input = std::fs::read_to_string(path)?;
    
    let waypoint_map = HashMap::<char, usize>::from_iter(
        "oygbvr"
            .chars()
            .rev()
            .enumerate()
            .map(|e| (e.1, e.0)
        )
    );

    let mut program = input.chars().collect::<Vec<char>>();
    program.sort_by(|a, b| {
        waypoint_map
            .get(a)
            .unwrap()
            .cmp(waypoint_map.get(b).unwrap())
    });

    let res = program
        .iter()
        .fold(0, |acc, pc| {
            let mut iter = "roygbv"
                .chars()
                .cycle()
                .skip(acc % 6)
                .peekable()
            ;

            let distance = if iter.peek().unwrap() == pc {
                6
            } else {
                iter.position(|ch| ch == *pc).unwrap()
            };

            acc + distance
        })
    ;

    Ok(res)
}