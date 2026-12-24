use advent_of_code_2026::read_input;
use std::collections::{HashSet, VecDeque};
use std::error::Error;

fn region(input: &str) -> Result<u64, Box<dyn Error>> {
    let rows: Vec<_> = input.lines().collect();
    let width = rows.first().ok_or("empty region")?.len();
    if width == 0 || rows.iter().any(|r| r.len() != width) {
        return Err("invalid region".into());
    }
    let grid: Vec<u8> = rows.iter().flat_map(|r| r.bytes()).collect();
    if grid.iter().any(|c| !b"#.@S".contains(c)) {
        return Err("invalid tile".into());
    }
    let mut remaining: HashSet<usize> = (0..grid.len()).filter(|&i| grid[i] != b'#').collect();
    let neighbors = |i: usize| -> Vec<usize> {
        let r = i / width;
        let c = i % width;
        [
            r.checked_sub(1).map(|r| r * width + c),
            (r + 1 < rows.len()).then_some(i + width),
            c.checked_sub(1).map(|_| i - 1),
            (c + 1 < width).then_some(i + 1),
        ]
        .into_iter()
        .flatten()
        .filter(|&j| grid[j] != b'#')
        .collect()
    };
    let mut total = 0u64;
    while let Some(&start) = remaining.iter().next() {
        remaining.remove(&start);
        let mut component = vec![start];
        let mut cursor = 0;
        while cursor < component.len() {
            for n in neighbors(component[cursor]) {
                if remaining.remove(&n) {
                    component.push(n);
                }
            }
            cursor += 1;
        }
        let mut robots: Vec<_> = component
            .iter()
            .copied()
            .filter(|&i| grid[i] == b'@')
            .collect();
        let shelters: HashSet<_> = component
            .iter()
            .copied()
            .filter(|&i| grid[i] == b'S')
            .collect();
        if robots.len() != shelters.len() {
            return Err("component has unequal robots and shelters".into());
        }
        if robots.is_empty() {
            continue;
        }
        robots.sort_unstable();
        let mut seen = HashSet::from([robots.clone()]);
        let mut queue = VecDeque::from([(robots, 0u64)]);
        let mut answer = None;
        while let Some((state, steps)) = queue.pop_front() {
            if state.iter().all(|p| shelters.contains(p)) {
                answer = Some(steps);
                break;
            }
            for (index, &position) in state.iter().enumerate() {
                for next in neighbors(position) {
                    if state.binary_search(&next).is_ok() {
                        continue;
                    }
                    let mut moved = state.clone();
                    moved[index] = next;
                    moved.sort_unstable();
                    if seen.insert(moved.clone()) {
                        queue.push_back((moved, steps + 1));
                    }
                }
            }
        }
        total = total
            .checked_add(answer.ok_or("no solution")?)
            .ok_or("sum overflow")?;
    }
    Ok(total)
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    input.trim().split("\n\n").try_fold(1u64, |product, map| {
        product
            .checked_mul(region(map)?)
            .ok_or_else(|| "product overflow".into())
    })
}

fn broadcast(input: &str) -> Result<u64, Box<dyn Error>> {
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashMap};
    let rows: Vec<_> = input.lines().collect();
    let width = rows.first().ok_or("empty region")?.len();
    if width == 0 || rows.iter().any(|r| r.len() != width) {
        return Err("invalid region".into());
    }
    let grid: Vec<_> = rows.iter().flat_map(|r| r.bytes()).collect();
    let starts: Vec<_> = grid
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| (c == b'@').then_some(i))
        .collect();
    let shelters: Vec<_> = grid
        .iter()
        .enumerate()
        .filter_map(|(i, &c)| (c == b'S').then_some(i))
        .collect();
    let neighbor = |i: usize, d: usize| -> Option<usize> {
        let r = i / width;
        let c = i % width;
        let j = match d {
            0 => r.checked_sub(1).map(|_| i - width),
            1 => (c + 1 < width).then_some(i + 1),
            2 => (r + 1 < rows.len()).then_some(i + width),
            _ => c.checked_sub(1).map(|_| i - 1),
        }?;
        (grid[j] != b'#').then_some(j)
    };
    let mut distances = Vec::new();
    for &start in &starts {
        let mut d = vec![u64::MAX; grid.len()];
        let mut queue = VecDeque::new();
        // Inputs have one robot and one shelter in each disconnected component.
        let mut reachable = HashSet::from([start]);
        let mut visit = vec![start];
        let mut k = 0;
        while k < visit.len() {
            for dir in 0..4 {
                if let Some(n) = neighbor(visit[k], dir)
                    && reachable.insert(n)
                {
                    visit.push(n);
                }
            }
            k += 1;
        }
        let goals: Vec<_> = shelters.iter().filter(|p| reachable.contains(p)).collect();
        if goals.len() != 1 || starts.iter().filter(|p| reachable.contains(p)).count() != 1 {
            return Err("broadcast requires one robot and shelter per component".into());
        }
        d[*goals[0]] = 0;
        queue.push_back(*goals[0]);
        while let Some(p) = queue.pop_front() {
            for dir in 0..4 {
                if let Some(n) = neighbor(p, dir)
                    && d[n] == u64::MAX
                {
                    d[n] = d[p] + 1;
                    queue.push_back(n);
                }
            }
        }
        distances.push(d);
    }
    let heuristic = |state: &[usize]| -> u64 {
        state
            .iter()
            .enumerate()
            .map(|(i, &p)| distances[i][p])
            .max()
            .unwrap_or(0)
    };
    let mut best = HashMap::from([(starts.clone(), 0u64)]);
    let mut heap = BinaryHeap::from([(Reverse(heuristic(&starts)), Reverse(0u64), starts)]);
    while let Some((_, Reverse(cost), state)) = heap.pop() {
        if best.get(&state) != Some(&cost) {
            continue;
        }
        if heuristic(&state) == 0 {
            return Ok(cost);
        }
        for dir in 0..4 {
            let next: Vec<_> = state
                .iter()
                .map(|&p| neighbor(p, dir).unwrap_or(p))
                .collect();
            let new_cost = cost + 1;
            if best.get(&next).is_none_or(|&old| new_cost < old) {
                let priority = new_cost + heuristic(&next);
                best.insert(next.clone(), new_cost);
                heap.push((Reverse(priority), Reverse(new_cost), next));
            }
        }
    }
    Err("no solution".into())
}

fn part2(input: &str) -> Result<u64, Box<dyn Error>> {
    input.trim().split("\n\n").try_fold(1u64, |p, map| {
        p.checked_mul(broadcast(map)?)
            .ok_or_else(|| "product overflow".into())
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(10)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{broadcast, part1, part2, region};
    #[test]
    fn examples() {
        assert_eq!(
            part1(include_str!("../data/day10/example.txt")).unwrap(),
            48384
        );
    }
    #[test]
    fn broadcast_examples() {
        let input = include_str!("../data/day10/example.txt");
        let results: Vec<_> = input
            .trim()
            .split("\n\n")
            .map(|r| broadcast(r).unwrap())
            .collect();
        assert_eq!(results, [21, 16, 34]);
        assert_eq!(part2(input).unwrap(), 21 * 16 * 34);
    }
    #[test]
    fn shared_corridor() {
        assert_eq!(region("#######\n#@@.SS#\n#######").unwrap(), 6);
    }
}
