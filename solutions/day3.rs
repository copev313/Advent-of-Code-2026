use advent_of_code_2026::read_input;
use std::error::Error;

fn parse_grid(input: &str) -> Result<Vec<&[u8]>, Box<dyn Error>> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let width = grid.first().ok_or("empty map")?.len();
    if width == 0 || grid.iter().any(|row| row.len() != width) {
        return Err("map must be a nonempty rectangle".into());
    }
    if grid
        .iter()
        .flat_map(|row| row.iter())
        .any(|&cell| cell != b'#' && cell != b'.')
    {
        return Err("invalid map character".into());
    }

    Ok(grid)
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    let grid = parse_grid(input)?;
    let width = grid[0].len();
    let mut squares = 0u64;
    for row in 0..grid.len() {
        for col in 0..width {
            if grid[row][col] != b'#' {
                continue;
            }
            for side in 1..(grid.len() - row).min(width - col) {
                if grid[row][col + side] == b'#'
                    && grid[row + side][col] == b'#'
                    && grid[row + side][col + side] == b'#'
                {
                    squares += 1;
                }
            }
        }
    }
    Ok(squares)
}

fn part2(input: &str) -> Result<u64, Box<dyn Error>> {
    let grid = parse_grid(input)?;
    let trees: Vec<(isize, isize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells.iter().enumerate().filter_map(move |(col, &cell)| {
                (cell == b'#').then_some((row as isize, col as isize))
            })
        })
        .collect();
    let is_tree = |row: isize, col: isize| {
        usize::try_from(row)
            .ok()
            .and_then(|r| grid.get(r))
            .and_then(|line| usize::try_from(col).ok().and_then(|c| line.get(c)))
            == Some(&b'#')
    };
    let mut edges = 0u64;
    for &(row, col) in &trees {
        for &(other_row, other_col) in &trees {
            let dr = other_row - row;
            let dc = other_col - col;
            if (dr != 0 || dc != 0)
                && is_tree(row + dc, col - dr)
                && is_tree(other_row + dc, other_col - dr)
            {
                edges += 1;
            }
        }
    }
    Ok(edges / 4)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(3)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    #[test]
    fn published_examples() {
        assert_eq!(part1(include_str!("../data/day3/example.txt")).unwrap(), 5);
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####\n").unwrap(), 30);
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#\n").unwrap(), 2);
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#\n").unwrap(), 1);
    }

    #[test]
    fn rotated_examples() {
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#.\n").unwrap(), 1);
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n").unwrap(), 5);
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######\n").unwrap(),
            196
        );
        assert_eq!(part2(include_str!("../data/day3/example.txt")).unwrap(), 6);
    }

    #[test]
    fn rectangular_and_invalid_maps() {
        assert_eq!(part1("##..\n##..\n").unwrap(), 1);
        assert_eq!(part1("...\n...\n").unwrap(), 0);
        assert!(part1("").is_err());
        assert!(part1("##\n#\n").is_err());
        assert!(part1("#x\n##\n").is_err());
    }
}
