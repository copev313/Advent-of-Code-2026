use advent_of_code_2026::read_input;
use std::collections::HashMap;
use std::error::Error;

type Point = (i64, i64);
enum Instruction<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

fn point(text: &str) -> Result<Point, Box<dyn Error>> {
    let (x, y) = text.split_once(',').ok_or("invalid coordinates")?;
    Ok((x.parse()?, y.parse()?))
}

fn solve(input: &str, target: &str) -> Result<Point, Box<dyn Error>> {
    let mut instructions = Vec::new();
    for line in input.lines() {
        let (name, rule) = line.split_once(" is ").ok_or("invalid instruction")?;
        let instruction = if let Some(p) = rule.strip_prefix("at ") {
            Instruction::At(point(p)?)
        } else if let Some(pair) = rule.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").ok_or("invalid midpoint")?;
            Instruction::Between(a, b)
        } else {
            let (offset, base) = rule.split_once(" from ").ok_or("invalid offset")?;
            Instruction::From(point(offset)?, base)
        };
        instructions.push((name, instruction));
    }
    let mut known = HashMap::new();
    loop {
        let mut changed = false;
        for (name, instruction) in &instructions {
            if known.contains_key(name) {
                continue;
            }
            let value = match instruction {
                Instruction::At(p) => Some(*p),
                Instruction::From((dx, dy), base) => known
                    .get(base)
                    .and_then(|&(x, y): &Point| Some((x.checked_add(*dx)?, y.checked_add(*dy)?))),
                Instruction::Between(a, b) => match (known.get(a), known.get(b)) {
                    (Some(&(x1, y1)), Some(&(x2, y2))) => {
                        let x = i128::from(x1) + i128::from(x2);
                        let y = i128::from(y1) + i128::from(y2);
                        if x % 2 == 0 && y % 2 == 0 {
                            Some((i64::try_from(x / 2)?, i64::try_from(y / 2)?))
                        } else {
                            None
                        }
                    }
                    _ => None,
                },
            };
            if let Some(p) = value {
                known.insert(*name, p);
                changed = true;
            }
        }
        for (name, instruction) in &instructions {
            let Some(&(x, y)) = known.get(name) else {
                continue;
            };
            match instruction {
                Instruction::From((dx, dy), base) => {
                    if !known.contains_key(base) {
                        known.insert(
                            *base,
                            (
                                x.checked_sub(*dx).ok_or("coordinate overflow")?,
                                y.checked_sub(*dy).ok_or("coordinate overflow")?,
                            ),
                        );
                        changed = true;
                    }
                }
                Instruction::Between(a, b) => {
                    for (missing, other) in [(*a, *b), (*b, *a)] {
                        if !known.contains_key(missing)
                            && let Some(&(ox, oy)) = known.get(other)
                        {
                            let px = 2 * i128::from(x) - i128::from(ox);
                            let py = 2 * i128::from(y) - i128::from(oy);
                            known.insert(missing, (i64::try_from(px)?, i64::try_from(py)?));
                            changed = true;
                        }
                    }
                }
                Instruction::At(_) => {}
            }
        }
        if let Some(&p) = known.get(target) {
            return Ok(p);
        }
        if !changed {
            return Err("cannot resolve target".into());
        }
    }
}

// Solve the simultaneous constraints using conjugate gradients on AᵀA.
// Each equation contains at most three nonzero coefficients.
fn simultaneous(input: &str, target: &str) -> Result<Point, Box<dyn Error>> {
    let mut indices = HashMap::new();
    let mut rows: Vec<(Vec<(&str, f64)>, Point)> = Vec::new();
    for line in input.lines() {
        let (name, rule) = line.split_once(" is ").ok_or("invalid instruction")?;
        let mut terms = vec![(name, 1.0)];
        let rhs = if let Some(value) = rule.strip_prefix("at ") {
            point(value)?
        } else if let Some(value) = rule.strip_prefix("between ") {
            let (a, b) = value.split_once(" and ").ok_or("invalid midpoint")?;
            terms.push((a, -0.5));
            terms.push((b, -0.5));
            (0, 0)
        } else {
            let (offset, base) = rule.split_once(" from ").ok_or("invalid offset")?;
            terms.push((base, -1.0));
            point(offset)?
        };
        for (name, _) in &terms {
            let next = indices.len();
            indices.entry(*name).or_insert(next);
        }
        rows.push((terms, rhs));
    }
    let target_index = *indices.get(target).ok_or("unknown target")?;
    let n = indices.len();
    let rows: Vec<_> = rows
        .into_iter()
        .map(|(terms, rhs)| {
            (
                terms
                    .into_iter()
                    .map(|(name, coefficient)| (indices[name], coefficient))
                    .collect::<Vec<_>>(),
                rhs,
            )
        })
        .collect();
    let apply = |v: &[f64]| {
        let mut out = vec![0.0; n];
        for (terms, _) in &rows {
            let dot: f64 = terms.iter().map(|&(i, c)| c * v[i]).sum();
            for &(i, c) in terms {
                out[i] += c * dot;
            }
        }
        out
    };
    let mut result = [0i64; 2];
    for (dimension, answer) in result.iter_mut().enumerate() {
        let mut rhs = vec![0.0; n];
        for (terms, p) in &rows {
            let value = if dimension == 0 { p.0 } else { p.1 } as f64;
            for &(i, c) in terms {
                rhs[i] += c * value;
            }
        }
        let mut values = vec![0.0; n];
        let mut residual = rhs;
        let mut direction = residual.clone();
        let mut norm: f64 = residual.iter().map(|v| v * v).sum();
        for _ in 0..(n * 50 + 100) {
            if norm.sqrt() < 1e-9 {
                break;
            }
            let applied = apply(&direction);
            let denom: f64 = direction.iter().zip(&applied).map(|(a, b)| a * b).sum();
            if denom <= 1e-30 {
                break;
            }
            let alpha = norm / denom;
            for i in 0..n {
                values[i] += alpha * direction[i];
                residual[i] -= alpha * applied[i];
            }
            let next: f64 = residual.iter().map(|v| v * v).sum();
            let beta = next / norm;
            for i in 0..n {
                direction[i] = residual[i] + beta * direction[i];
            }
            norm = next;
        }
        let max_error = rows
            .iter()
            .map(|(terms, p)| {
                let expected = if dimension == 0 { p.0 } else { p.1 } as f64;
                (terms.iter().map(|&(i, c)| c * values[i]).sum::<f64>() - expected).abs()
            })
            .fold(0.0, f64::max);
        let value = values[target_index];
        if max_error > 1e-5 || (value - value.round()).abs() > 1e-4 || !value.is_finite() {
            return Err("unable to resolve integer target accurately".into());
        }
        *answer = value.round() as i64;
    }
    Ok((result[0], result[1]))
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(7)?;
    let (x, y) = solve(&input, "SHOVEL")?;
    println!("Part 1: {x},{y}");
    let (x, y) = simultaneous(&input, "X")?;
    println!("Part 2: {x},{y}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{simultaneous, solve};
    #[test]
    fn example() {
        assert_eq!(
            solve(include_str!("../data/day7/example.txt"), "SHOVEL").unwrap(),
            (10185, 13797)
        );
    }
    #[test]
    fn alternate_target() {
        assert_eq!(
            solve("A is +2,+3 from X\nA is at 5,9", "X").unwrap(),
            (3, 6)
        );
        assert_eq!(
            solve("M is between X and A\nM is at 5,7\nA is at 2,4", "X").unwrap(),
            (8, 10)
        );
        assert_eq!(
            solve("X is -2,+8 from A\nA is at 123,456", "X").unwrap(),
            (121, 464)
        );
    }
    #[test]
    fn simultaneous_constraints() {
        let input = "A is at 0,0\nB is at 12,18\nX is between A and Y\nY is between X and B";
        assert_eq!(simultaneous(input, "X").unwrap(), (4, 6));
        assert_eq!(
            simultaneous(include_str!("../data/day7/input.txt"), "X").unwrap(),
            (12302, 19857)
        );
    }
    #[test]
    fn invalid_dependencies() {
        assert!(solve("SHOVEL is +0,+0 from SHOVEL", "SHOVEL").is_err());
        assert!(
            solve(
                "SHOVEL is between A and B\nA is at 0,0\nB is at 1,0",
                "SHOVEL"
            )
            .is_err()
        );
    }
}
