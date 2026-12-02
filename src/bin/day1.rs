type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() -> Result<()> {
    let path = std::env::args().nth(2).expect("Expected a path to a puzzle input.");
    
    println!("Day (1) - Part (1): {}", part1(&path)?);
    println!("Day (1) - Part (2): {}", part2(&path)?);

    Ok(())
}

fn part1(path: &str) -> Result<u32> {
    let mut map = std::collections::HashMap::<u32, u32>::new();

    let input = std::fs::read_to_string(path)?;

    for line in input.lines() {
        let line = line.trim();
        let entry = map.entry(line.parse()?).or_insert(0);
        *entry += 1;
    }

    let mut vec = map
        .iter()
        .collect::<Vec<(&u32, &u32)>>()
    ;

    vec.sort_by(|l, r| l.1.cmp(r.1));
    vec.reverse();

    let res = vec.iter()
        .take(3)
        .map(|e| e.0)
        .product::<u32>()
    ;

    Ok(res)
}

fn part2(path: &str) -> Result<u32> {
    let mut map = std::collections::HashMap::<u32, u32>::new();

    let input = std::fs::read_to_string(path)?;

    for line in input.lines() {
        let line = line.trim();
        let entry = map.entry(line.parse()?).or_insert(0);
        *entry += 1;
    }

    let mut vec = map
        .iter()
        .collect::<Vec<(&u32, &u32)>>()
    ;

    vec.sort_by(|l, r| l.1.cmp(r.1));

    let res = vec.iter()
        .take(3)
        .map(|e| e.0)
        .product::<u32>()
    ;

    Ok(res)
}