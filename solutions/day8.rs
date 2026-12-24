use advent_of_code_2026::read_input;
use std::error::Error;

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))
        .ok_or("missing seed")?;
    if seed.len() < 2 || !seed.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err("invalid seed".into());
    }
    let start: usize = lines
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .ok_or("missing password start")?
        .parse()?;
    let length: usize = lines
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .ok_or("missing password length")?
        .parse()?;
    if start == 0 || lines.next().is_some() {
        return Err("invalid parameters".into());
    }
    let end = (start - 1)
        .checked_add(length)
        .ok_or("password range overflow")?;
    let mut sequence = seed.as_bytes().to_vec();
    let mut step = 1usize;
    while sequence.len() < end {
        let first = step - 1;
        let last = first.checked_add(step).ok_or("step overflow")?;
        if last > sequence.len() {
            return Err("seed too short for extension step".into());
        }
        for index in (first..last).rev() {
            sequence.push(sequence[index]);
        }
        step += 1;
    }
    Ok(String::from_utf8(sequence[start - 1..end].to_vec())?)
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))
        .ok_or("missing seed")?;
    if seed.len() < 2 || !seed.bytes().all(|b| b.is_ascii_lowercase()) {
        return Err("invalid seed".into());
    }
    let start: u128 = lines
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .ok_or("missing start")?
        .parse()?;
    let length: usize = lines
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .ok_or("missing length")?
        .parse()?;
    if start == 0 || lines.next().is_some() {
        return Err("invalid parameters".into());
    }
    let start = start
        .checked_add(100_000_000_000_000)
        .ok_or("start overflow")?
        - 1;
    let seed_len = seed.len() as u128;
    let mut answer = String::new();
    for offset in 0..length {
        let mut index = start.checked_add(offset as u128).ok_or("range overflow")?;
        while index >= seed_len {
            let mut low = 1u128;
            let mut high = 1u128;
            let extent = |n: u128| {
                n.checked_mul(n + 1)
                    .and_then(|v| v.checked_div(2))
                    .and_then(|v| seed_len.checked_add(v))
            };
            while extent(high).is_some_and(|end| end <= index) {
                high = high.checked_mul(2).ok_or("position too large")?;
            }
            while low < high {
                let mid = low + (high - low) / 2;
                if extent(mid).is_none_or(|end| end > index) {
                    high = mid;
                } else {
                    low = mid + 1;
                }
            }
            let step = low;
            let previous = extent(step - 1).ok_or("position too large")?;
            index = (2 * step - 2)
                .checked_sub(index - previous)
                .ok_or("invalid extension")?;
        }
        answer.push(seed.as_bytes()[index as usize] as char);
    }
    Ok(answer)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(8)?;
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
            part1(include_str!("../data/day8/example.txt")).unwrap(),
            "dceacbed"
        );
    }
    #[test]
    fn distant_example() {
        assert_eq!(
            part2(include_str!("../data/day8/example.txt")).unwrap(),
            "edebcaac"
        );
    }
    #[test]
    fn positions_and_invalid_input() {
        assert_eq!(
            part1("Seed: abcde\nPassword start: 1\nPassword length: 6\n").unwrap(),
            "abcdea"
        );
        assert!(part1("Seed: abc\nPassword start: 0\nPassword length: 1\n").is_err());
        assert!(part1("Seed: a\nPassword start: 1\nPassword length: 1\n").is_err());
        assert!(part2("Seed: a\nPassword start: 1\nPassword length: 1\n").is_err());
    }
}
