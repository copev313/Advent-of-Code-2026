use advent_of_code_2026::read_input;
use std::error::Error;

fn shortest_period(barcode: &str) -> Result<usize, Box<dyn Error>> {
    let bytes = barcode.as_bytes();
    if bytes.is_empty() || bytes.iter().any(|color| !b"roygbv?".contains(color)) {
        return Err("invalid barcode".into());
    }
    for period in 1..=bytes.len() {
        let mut colors = vec![None; period];
        let mut compatible = true;
        for (index, &color) in bytes.iter().enumerate() {
            if color == b'?' {
                continue;
            }
            let slot = &mut colors[index % period];
            if slot.is_some_and(|known| known != color) {
                compatible = false;
                break;
            }
            *slot = Some(color);
        }
        if compatible {
            return Ok(period);
        }
    }
    unreachable!("a barcode is always compatible with its full length")
}

fn part1(input: &str) -> Result<usize, Box<dyn Error>> {
    input.lines().try_fold(0usize, |total, line| {
        total
            .checked_add(shortest_period(line)?)
            .ok_or_else(|| "instruction total overflow".into())
    })
}

fn part2(input: &str) -> Result<usize, Box<dyn Error>> {
    shortest_period(&input.lines().collect::<String>())
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(4)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{part1, part2, shortest_period};

    #[test]
    fn published_example() {
        assert_eq!(part1(include_str!("../data/day4/example.txt")).unwrap(), 16);
        for (barcode, expected) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ] {
            assert_eq!(shortest_period(barcode).unwrap(), expected);
        }
    }

    #[test]
    fn published_part2_example() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(input).unwrap(), 16);
        assert_eq!(part2("r?\nb").unwrap(), 3);
    }

    #[test]
    fn checks_conflicts_across_unknowns() {
        assert_eq!(shortest_period("r?b").unwrap(), 3);
        assert_eq!(shortest_period("rgb").unwrap(), 3);
        assert!(shortest_period("").is_err());
        assert!(shortest_period("rx").is_err());
    }
}
