use advent_of_code_2026::read_input;
use std::error::Error;

// Directions are up, right, down, left; each trace connects exactly two.
const SHAPES: [(u8, u64); 6] = [(5, 2), (10, 3), (6, 5), (12, 7), (3, 11), (9, 13)];

fn neighbors(index: usize, width: usize, height: usize) -> [Option<usize>; 4] {
    let row = index / width;
    let col = index % width;
    [
        row.checked_sub(1).map(|r| r * width + col),
        (col + 1 < width).then_some(index + 1),
        (row + 1 < height).then_some(index + width),
        col.checked_sub(1).map(|c| row * width + c),
    ]
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    let lines: Vec<_> = input.lines().collect();
    let width = lines.first().ok_or("empty board")?.len();
    if width == 0 || lines.iter().any(|line| line.len() != width) {
        return Err("invalid board dimensions".into());
    }
    let height = lines.len();
    let mut board: Vec<u8> = Vec::new();
    for line in lines {
        for cell in line.bytes() {
            board.push(match cell {
                b'#' => 0,
                b'.' => 0b11_1111,
                b'|' => 1,
                b'-' => 2,
                b'F' => 4,
                b'7' => 8,
                b'L' => 16,
                b'J' => 32,
                _ => return Err("invalid tile".into()),
            });
        }
    }
    propagate(&mut board, width, height)?;
    Ok(score(&board, width))
}

fn propagate(board: &mut [u8], width: usize, height: usize) -> Result<(), Box<dyn Error>> {
    loop {
        let mut changed = false;
        for r in 0..height {
            for c in 0..width {
                let index = r * width + c;
                if board[index] == 0 {
                    continue;
                }
                let neighbors = neighbors(index, width, height);
                // A shape survives only if each neighbor can agree on its shared edge.
                let mut allowed = board[index];
                for (shape, &(mask, _)) in SHAPES.iter().enumerate() {
                    if allowed & (1 << shape) == 0 {
                        continue;
                    }
                    for (direction, neighbor) in neighbors.iter().enumerate() {
                        let connected = mask & (1 << direction) != 0;
                        let possible = match *neighbor {
                            None => !connected,
                            Some(i) if board[i] == 0 => !connected,
                            Some(i) => {
                                SHAPES.iter().enumerate().any(|(other, &(other_mask, _))| {
                                    board[i] & (1 << other) != 0
                                        && (other_mask & (1 << ((direction + 2) % 4)) != 0)
                                            == connected
                                })
                            }
                        };
                        if !possible {
                            allowed &= !(1 << shape);
                            break;
                        }
                    }
                }
                if allowed == 0 {
                    return Err("inconsistent board".into());
                }
                if allowed != board[index] {
                    board[index] = allowed;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

fn score(board: &[u8], width: usize) -> u64 {
    let mut total = 0u64;
    for (i, &domain) in board.iter().enumerate() {
        if domain.count_ones() == 1 {
            let cost = SHAPES[domain.trailing_zeros() as usize].1;
            total += cost * (1 + (i / width) as u64 + 1000 * (i % width) as u64);
        }
    }
    total
}

// Validate a proposed repair as a certificate: every tile must match the input,
// every connection must be reciprocal, and all traces must form one circuit.
fn part2(input: &str, repair: &str) -> Result<u64, Box<dyn Error>> {
    let original: Vec<_> = input.lines().collect();
    let fixed: Vec<_> = repair.lines().collect();
    let height = original.len();
    let width = original.first().ok_or("empty board")?.len();
    if width == 0
        || fixed.len() != height
        || original.iter().chain(&fixed).any(|row| row.len() != width)
    {
        return Err("invalid board dimensions".into());
    }
    let mut board = Vec::with_capacity(width * height);
    for (source, solution) in original.iter().zip(&fixed) {
        for (before, after) in source.bytes().zip(solution.bytes()) {
            if (before == b'.' && after == b'#') || (before != b'.' && before != after) {
                return Err("repair changed a fixed tile".into());
            }
            board.push(match after {
                b'#' => 0u8,
                b'|' => 1,
                b'-' => 2,
                b'F' => 4,
                b'7' => 8,
                b'L' => 16,
                b'J' => 32,
                _ => return Err("invalid repair tile".into()),
            });
        }
    }
    let start = board
        .iter()
        .position(|&tile| tile != 0)
        .ok_or("no traces")?;
    let mut visited = vec![false; board.len()];
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        if visited[i] {
            continue;
        }
        visited[i] = true;
        let neighbors = neighbors(i, width, height);
        let mask = SHAPES[board[i].trailing_zeros() as usize].0;
        for (direction, neighbor) in neighbors.into_iter().enumerate() {
            if mask & (1 << direction) == 0 {
                continue;
            }
            let j = neighbor.ok_or("trace leaves board")?;
            if board[j] == 0
                || SHAPES[board[j].trailing_zeros() as usize].0 & (1 << ((direction + 2) % 4)) == 0
            {
                return Err("unmatched connection".into());
            }
            stack.push(j);
        }
    }
    if board
        .iter()
        .enumerate()
        .any(|(i, &tile)| tile != 0 && !visited[i])
    {
        return Err("multiple circuits".into());
    }
    Ok(score(&board, width))
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(9)?;
    println!("Part 1: {}", part1(&input)?);
    println!(
        "Part 2: {}",
        part2(&input, include_str!("../data/day9/repaired.txt"))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    #[test]
    fn repair_certificate() {
        let repair = "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n";
        assert_eq!(
            part2(include_str!("../data/day9/example.txt"), repair).unwrap(),
            662985
        );
        assert!(part2("...#...\n...#...", "F-7#F-7\nL-J#L-J").is_err());
        assert!(part2("...\n...\n...", "F-7\n|#|\nL-J").is_err());
        assert!(part2("F-7\n|#|\nL-J", "F-7\n|#|\nL-7").is_err());
        assert_eq!(
            part2(
                include_str!("../data/day9/input.txt"),
                include_str!("../data/day9/repaired.txt")
            )
            .unwrap(),
            8720442845
        );
    }
    #[test]
    fn examples() {
        assert_eq!(
            part1(include_str!("../data/day9/example.txt")).unwrap(),
            290521
        );
        assert_eq!(part1("F-7\n|#|\nL-J\n").unwrap(), 50104);
        assert_eq!(part1("..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n").unwrap(), 1853455);
    }
}
