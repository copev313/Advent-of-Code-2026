use advent_of_code_2026::read_input;
use std::error::Error;

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    Reflect(i64),
}
#[derive(Clone, Copy)]
enum Condition {
    Less(i64),
    Greater(i64),
    Always,
}
#[derive(Clone, Copy)]
struct Instruction {
    op: Op,
    condition: Condition,
}

fn parse(input: &str) -> Result<Vec<Instruction>, Box<dyn Error>> {
    input
        .lines()
        .map(|line| {
            let (operation, condition) = line.split_once(" if ").unwrap_or((line, ""));
            let operation = operation
                .strip_prefix("acc = ")
                .ok_or("invalid instruction")?;
            let op = if let Some(n) = operation.strip_prefix("acc + ") {
                Op::Add(n.parse()?)
            } else if let Some(n) = operation.strip_suffix(" - acc") {
                Op::Reflect(n.parse()?)
            } else {
                return Err("invalid operation".into());
            };
            let condition = if condition.is_empty() {
                Condition::Always
            } else if let Some(n) = condition.strip_prefix("acc < ") {
                Condition::Less(n.parse()?)
            } else if let Some(n) = condition.strip_prefix("acc > ") {
                Condition::Greater(n.parse()?)
            } else {
                return Err("invalid condition".into());
            };
            Ok(Instruction { op, condition })
        })
        .collect()
}

fn run(program: &[Instruction], mut acc: i64) -> Result<i64, Box<dyn Error>> {
    for instruction in program {
        let applies = match instruction.condition {
            Condition::Always => true,
            Condition::Less(n) => acc < n,
            Condition::Greater(n) => acc > n,
        };
        if applies {
            acc = match instruction.op {
                Op::Add(n) => acc.checked_add(n),
                Op::Reflect(n) => n.checked_sub(acc),
            }
            .ok_or("accumulator overflow")?;
        }
    }
    Ok(acc)
}

fn part2(program: &[Instruction]) -> u128 {
    // Reverse each branch, retaining only inputs that satisfy its condition.
    let mut ranges = vec![(2026i128, 2026i128)];
    for instruction in program.iter().rev() {
        let mut next = Vec::new();
        for &(lo, hi) in &ranges {
            let (a, b) = match instruction.op {
                Op::Add(n) => (lo - i128::from(n), hi - i128::from(n)),
                Op::Reflect(n) => (i128::from(n) - hi, i128::from(n) - lo),
            };
            let (yes_lo, yes_hi, no_lo, no_hi) = match instruction.condition {
                Condition::Always => (i128::MIN, i128::MAX, 1, 0),
                Condition::Less(n) => (i128::MIN, i128::from(n) - 1, i128::from(n), i128::MAX),
                Condition::Greater(n) => (i128::from(n) + 1, i128::MAX, i128::MIN, i128::from(n)),
            };
            let add = |out: &mut Vec<(i128, i128)>, l: i128, h: i128| {
                if l <= h {
                    out.push((l, h));
                }
            };
            add(&mut next, a.max(yes_lo), b.min(yes_hi));
            add(&mut next, lo.max(no_lo), hi.min(no_hi));
        }
        next.sort_unstable();
        ranges.clear();
        for (lo, hi) in next {
            if let Some(last) = ranges.last_mut()
                && lo <= last.1.saturating_add(1)
            {
                last.1 = last.1.max(hi);
            } else {
                ranges.push((lo, hi));
            }
        }
    }
    ranges
        .into_iter()
        .map(|(lo, hi)| (hi - lo + 1) as u128)
        .sum()
}

fn main() -> Result<(), Box<dyn Error>> {
    let program = parse(&read_input(11)?)?;
    println!("Part 1: {}", run(&program, 2026)?);
    println!("Part 2: {}", part2(&program));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{parse, part2, run};
    #[test]
    fn example() {
        assert_eq!(
            run(
                &parse(include_str!("../data/day11/example.txt")).unwrap(),
                2026
            )
            .unwrap(),
            3545
        );
    }
    #[test]
    fn reverse_example() {
        assert_eq!(
            part2(&parse(include_str!("../data/day11/example.txt")).unwrap()),
            40
        );
    }
    #[test]
    fn strict_conditions() {
        assert_eq!(
            run(
                &parse("acc = acc + 7 if acc < 3\nacc = 8 - acc if acc > 3").unwrap(),
                3
            )
            .unwrap(),
            3
        );
    }
}
