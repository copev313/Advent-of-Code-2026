use advent_of_code_2026::read_input;
use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;

type Graph = HashMap<u64, HashSet<u64>>;

fn parse(input: &str) -> Result<Graph, Box<dyn Error>> {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (source, neighbors) = line.split_once('-').ok_or("invalid connection")?;
        let source: u64 = source.parse()?;
        for neighbor in neighbors.split(',') {
            let neighbor: u64 = neighbor.parse()?;
            if source == neighbor {
                return Err("self connection".into());
            }
            graph.entry(source).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(source);
        }
    }
    Ok(graph)
}

fn distances(graph: &Graph, start: u64) -> HashMap<u64, usize> {
    let mut result = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let next_distance = result[&node] + 1;
        for &neighbor in &graph[&node] {
            if let std::collections::hash_map::Entry::Vacant(entry) = result.entry(neighbor) {
                entry.insert(next_distance);
                queue.push_back(neighbor);
            }
        }
    }
    result
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    let graph = parse(input)?;
    let corners: Vec<_> = graph
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
        .collect();
    if corners.len() != 4 {
        return Err("expected four corners".into());
    }
    let distances: Vec<_> = corners
        .into_iter()
        .map(|corner| distances(&graph, corner))
        .collect();
    if distances.iter().any(|d| d.len() != graph.len()) {
        return Err("disconnected grid".into());
    }
    let centers: Vec<_> = graph
        .keys()
        .filter(|&&id| distances.iter().all(|d| d[&id] == distances[0][&id]))
        .copied()
        .collect();
    match centers.as_slice() {
        [center] => Ok(*center),
        _ => Err("grid does not have a unique center".into()),
    }
}

fn locate(
    input: &str,
    anchors: [(u64, (i64, i64)); 3],
    target: u64,
) -> Result<(i64, i64), Box<dyn Error>> {
    let graph = parse(input)?;
    let corners: Vec<_> = graph
        .iter()
        .filter_map(|(&id, n)| (n.len() == 2).then_some(id))
        .collect();
    if corners.len() != 4 {
        return Err("expected four corners".into());
    }
    let origin = distances(&graph, corners[0]);
    if origin.len() != graph.len() {
        return Err("disconnected grid".into());
    }
    let mut others = corners[1..].to_vec();
    others.sort_unstable_by_key(|id| origin[id]);
    let side = origin[&others[0]] as i64;
    if side == 0 || origin[&others[1]] as i64 != side || origin[&others[2]] as i64 != 2 * side {
        return Err("invalid grid corners".into());
    }
    let x_corner = distances(&graph, others[0]);
    let y_corner = distances(&graph, others[1]);
    let point = |id: u64| -> Result<(i64, i64), Box<dyn Error>> {
        let d = *origin.get(&id).ok_or("light not found")? as i64;
        Ok((
            (d - x_corner[&id] as i64 + side) / 2,
            (d - y_corner[&id] as i64 + side) / 2,
        ))
    };
    let base = point(anchors[0].0)?;
    let transform = |(x, y): (i64, i64), swap: bool, sx: i64, sy: i64| {
        let (x, y) = if swap { (y, x) } else { (x, y) };
        (sx * x, sy * y)
    };
    for swap in [false, true] {
        for sx in [-1, 1] {
            for sy in [-1, 1] {
                let b = transform(base, swap, sx, sy);
                let offset = (anchors[0].1.0 - b.0, anchors[0].1.1 - b.1);
                let oriented = |p| {
                    let p = transform(p, swap, sx, sy);
                    (p.0 + offset.0, p.1 + offset.1)
                };
                if oriented(point(anchors[1].0)?) == anchors[1].1
                    && oriented(point(anchors[2].0)?) == anchors[2].1
                {
                    return Ok(oriented(point(target)?));
                }
            }
        }
    }
    Err("anchors do not match grid orientation".into())
}

fn part2(input: &str) -> Result<(i64, i64), Box<dyn Error>> {
    locate(input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(6)?;
    println!("Part 1: {}", part1(&input)?);
    let (x, y) = part2(&input)?;
    println!("Part 2: {x},{y}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{locate, part1};
    #[test]
    fn published_example() {
        assert_eq!(part1(include_str!("../data/day6/example.txt")).unwrap(), 6);
    }
    #[test]
    fn oriented_example() {
        assert_eq!(
            locate(
                include_str!("../data/day6/example.txt"),
                [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
                7
            )
            .unwrap(),
            (12, 22)
        );
    }
    #[test]
    fn rejects_disconnected_and_even_grids() {
        assert!(part1("1-2,3\n2-4\n3-4\n").is_err());
        assert!(part1("1-2\n3-4\n").is_err());
    }
}
