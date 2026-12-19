use advent_of_code_2026::read_input;
use std::collections::HashSet;
use std::error::Error;

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Octal,
    Backspace,
}

fn parse_buttons(input: &str) -> Result<Vec<Button>, Box<dyn Error>> {
    input
        .split_whitespace()
        .map(|token| {
            let body = token
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .ok_or("invalid button")?;
            let button = if body == "oct" {
                Button::Octal
            } else if body == "bksp" {
                Button::Backspace
            } else if let Some(n) = body.strip_prefix('*') {
                Button::Multiply(n.parse()?)
            } else if let Some(n) = body.strip_prefix('/') {
                let divisor = n.parse()?;
                if divisor == 0 {
                    return Err("division by zero".into());
                }
                Button::Divide(divisor)
            } else if let Some((a, b)) = body.split_once("->") {
                if a.len() != 1
                    || b.len() != 1
                    || !a.as_bytes()[0].is_ascii_digit()
                    || !b.as_bytes()[0].is_ascii_digit()
                {
                    return Err("invalid replacement".into());
                }
                Button::Replace(a.chars().next().unwrap(), b.chars().next().unwrap())
            } else {
                if body.len() != 1 || !body.as_bytes()[0].is_ascii_digit() {
                    return Err("invalid digit button".into());
                }
                Button::Append(body.parse()?)
            };
            Ok(button)
        })
        .collect()
}

fn press(button: &Button, value: u64) -> Result<u64, Box<dyn Error>> {
    Ok(match button {
        Button::Append(digit) => value
            .checked_mul(10)
            .and_then(|v| v.checked_add(*digit))
            .ok_or("display overflow")?,
        Button::Multiply(factor) => value.checked_mul(*factor).ok_or("display overflow")?,
        Button::Divide(divisor) => value / divisor,
        Button::Replace(from, to) => value.to_string().replace(*from, &to.to_string()).parse()?,
        Button::Octal => format!("{value:o}").parse()?,
        Button::Backspace => value / 10,
    })
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    let buttons = parse_buttons(input)?;
    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0];
    for _ in 0..3 {
        let mut next = Vec::new();
        for value in frontier {
            for button in &buttons {
                let result = press(button, value)?;
                if seen.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }
    seen.into_iter().try_fold(0u64, |sum, value| {
        sum.checked_add(value).ok_or_else(|| "sum overflow".into())
    })
}

fn part2(input: &str) -> Result<u64, Box<dyn Error>> {
    let buttons = parse_buttons(input)?;
    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];
    while let Some(value) = frontier.pop() {
        for button in &buttons {
            let result = press(button, value)?;
            if result <= 9999 && seen.insert(result) {
                frontier.push(result);
            }
        }
    }
    Ok(seen.into_iter().sum())
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(5)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Button, part1, part2, press};
    #[test]
    fn published_example() {
        assert_eq!(
            part1(include_str!("../data/day5/example.txt")).unwrap(),
            4268
        );
    }
    #[test]
    fn part2_example_and_display_limit() {
        assert_eq!(
            part2(include_str!("../data/day5/example.txt")).unwrap(),
            35_332_647
        );
        assert_eq!(part2("[9]").unwrap(), 9 + 99 + 999 + 9999);
    }
    #[test]
    fn button_operations() {
        assert_eq!(press(&Button::Append(3), 3).unwrap(), 33);
        assert_eq!(press(&Button::Multiply(11), 123).unwrap(), 1353);
        assert_eq!(press(&Button::Divide(7), 118).unwrap(), 16);
        assert_eq!(press(&Button::Replace('0', '8'), 0).unwrap(), 8);
        assert_eq!(press(&Button::Replace('1', '8'), 101).unwrap(), 808);
        assert_eq!(press(&Button::Octal, 123).unwrap(), 173);
        assert_eq!(press(&Button::Backspace, 2).unwrap(), 0);
        assert!(part1("[/0]").is_err());
    }
}
