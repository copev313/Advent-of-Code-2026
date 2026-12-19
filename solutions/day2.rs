use advent_of_code_2026::read_input;
use std::error::Error;

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    let mut position = 0usize;
    let mut distance = 0u64;
    for color in input.trim().bytes() {
        let next = b"roygbv"
            .iter()
            .position(|&waypoint| waypoint == color)
            .ok_or("invalid waypoint color")?;
        let steps = (next + 6 - position + 5) % 6 + 1;
        distance = distance
            .checked_add(steps as u64)
            .ok_or("distance overflow")?;
        position = next;
    }
    Ok(distance)
}

fn part2(input: &str) -> Result<u64, Box<dyn Error>> {
    let mut counts = [0usize; 6];
    for color in input.trim().bytes() {
        let index = b"roygbv"
            .iter()
            .position(|&waypoint| waypoint == color)
            .ok_or("invalid waypoint color")?;
        counts[index] += 1;
    }

    let mut position = 0usize;
    let mut distance = 0u64;
    while counts.iter().any(|&count| count > 0) {
        for steps in (1..=6).rev() {
            let next = (position + steps) % 6;
            if counts[next] > 0 {
                counts[next] -= 1;
                distance = distance
                    .checked_add(steps as u64)
                    .ok_or("distance overflow")?;
                position = next;
                break;
            }
        }
    }
    Ok(distance)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(2)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    #[test]
    fn published_examples() {
        assert_eq!(part1(include_str!("../data/day2/example.txt")).unwrap(), 16);
        assert_eq!(part1("roygbv").unwrap(), 11);
        assert_eq!(part1("vbgyor").unwrap(), 30);
        assert_eq!(part1("vvvvvv").unwrap(), 35);
    }

    #[test]
    fn published_part2_examples() {
        assert_eq!(part2("rybryb").unwrap(), 32);
        assert_eq!(part2("vrvbvg").unwrap(), 33);
        assert_eq!(part2("groovyyoyo").unwrap(), 55);
        assert_eq!(part2("roygbvroygbvroygbv").unwrap(), 103);
    }

    #[test]
    fn rejects_invalid_colors() {
        assert!(part1("rx").is_err());
        assert!(part2("rx").is_err());
    }
}
