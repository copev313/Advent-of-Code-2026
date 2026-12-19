use advent_of_code_2026::read_input;
use std::collections::HashMap;
use std::error::Error;

fn product_of_three(input: &str, most_common: bool) -> Result<u64, Box<dyn Error>> {
    let mut counts = HashMap::new();
    for line in input.lines().filter(|line| !line.trim().is_empty()) {
        let id: u64 = line.trim().parse()?;
        *counts.entry(id).or_insert(0usize) += 1;
    }

    let mut ids: Vec<_> = counts.into_iter().collect();
    ids.sort_unstable_by_key(|entry| entry.1);
    if most_common {
        ids.reverse();
    }
    if ids.len() < 3 {
        return Err("expected at least three distinct IDs".into());
    }
    if ids.len() > 3 && ids[2].1 == ids[3].1 {
        return Err("third selected ID is tied".into());
    }
    ids.iter().take(3).try_fold(1u64, |product, (id, _)| {
        product
            .checked_mul(*id)
            .ok_or_else(|| "ID product overflowed".into())
    })
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    product_of_three(input, true)
}

fn part2(input: &str) -> Result<u64, Box<dyn Error>> {
    product_of_three(input, false)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    #[test]
    fn published_example() {
        assert_eq!(
            part1(include_str!("../data/day1/example.txt")).unwrap(),
            186_276
        );
    }

    #[test]
    fn published_example_part2() {
        assert_eq!(
            part2(include_str!("../data/day1/example.txt")).unwrap(),
            193_050
        );
    }

    #[test]
    fn rejects_ambiguous_or_invalid_input() {
        assert!(part1("1\n2\n3\n4\n").is_err());
        assert!(part2("1\n2\n3\n4\n").is_err());
        assert!(part1("1\n2\n").is_err());
        assert!(part1("1\n2\ninvalid\n").is_err());
    }
}
