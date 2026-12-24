use advent_of_code_2026::read_input;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::error::Error;

type Matrix = [[u64; 4]; 4];
struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

fn parse(input: &str) -> Result<HashMap<u8, Room>, Box<dyn Error>> {
    let chunks: Vec<_> = input.trim().split("\n\n").collect();
    if !chunks.len().is_multiple_of(3) {
        return Err("invalid room blocks".into());
    }
    let mut rooms = HashMap::new();
    for group in chunks.chunks(3) {
        let name = group[0]
            .trim()
            .strip_prefix("Room \"")
            .and_then(|s| s.strip_suffix("\":"))
            .ok_or("invalid room name")?
            .as_bytes();
        if name.len() != 1 {
            return Err("invalid room name".into());
        }
        let recursive: Vec<Vec<u8>> = group[1].lines().map(|s| s.as_bytes().to_vec()).collect();
        let mundane: Vec<Vec<u8>> = group[2].lines().map(|s| s.as_bytes().to_vec()).collect();
        let n = recursive.len();
        if n == 0
            || n.is_multiple_of(2)
            || mundane.len() != n
            || recursive.iter().chain(&mundane).any(|r| r.len() != n)
        {
            return Err("invalid room dimensions".into());
        }
        rooms.insert(name[0], Room { recursive, mundane });
    }
    Ok(rooms)
}

fn shortest(n: usize, edges: &[Vec<(usize, u64)>], starts: &[usize]) -> Vec<u64> {
    let mut dist = vec![u64::MAX; n];
    let mut heap = BinaryHeap::new();
    for &v in starts {
        dist[v] = 0;
        heap.push((Reverse(0u64), v));
    }
    while let Some((Reverse(d), u)) = heap.pop() {
        if d != dist[u] {
            continue;
        }
        for &(v, cost) in &edges[u] {
            if let Some(candidate) = d.checked_add(cost)
                && candidate < dist[v]
            {
                dist[v] = candidate;
                heap.push((Reverse(candidate), v));
            }
        }
    }
    dist
}

fn base(room: &Room) -> Result<Matrix, Box<dyn Error>> {
    let n = room.mundane.len();
    let mut edges = vec![Vec::new(); n * n];
    for r in 0..n {
        for c in 0..n {
            if room.mundane[r][c] == b'.' {
                for (rr, cc) in [
                    (r.wrapping_sub(1), c),
                    (r, c + 1),
                    (r + 1, c),
                    (r, c.wrapping_sub(1)),
                ] {
                    if rr < n && cc < n && room.mundane[rr][cc] == b'.' {
                        edges[r * n + c].push((rr * n + cc, 1));
                    }
                }
            }
        }
    }
    let mid = n / 2;
    let ports = [mid, mid * n + n - 1, (n - 1) * n + mid, mid * n];
    if ports.iter().any(|&i| room.mundane[i / n][i % n] != b'.') {
        return Err("missing central doorway".into());
    }
    let mut matrix = [[0; 4]; 4];
    for (i, &port) in ports.iter().enumerate() {
        let d = shortest(n * n, &edges, &[port]);
        for (j, &target) in ports.iter().enumerate() {
            matrix[i][j] = d[target];
        }
    }
    Ok(matrix)
}

fn expand(
    room: &Room,
    previous: &HashMap<u8, Matrix>,
    full: bool,
) -> Result<(Matrix, u64), Box<dyn Error>> {
    let n = room.recursive.len();
    let node = |r: usize, c: usize, d: usize| (r * n + c) * 4 + d;
    let mut edges = vec![Vec::new(); n * n * 4];
    for r in 0..n {
        for c in 0..n {
            let matrix = previous.get(&room.recursive[r][c]).ok_or("unknown room")?;
            for (d, row) in matrix.iter().enumerate() {
                for (e, &cost) in row.iter().enumerate() {
                    if cost != u64::MAX {
                        edges[node(r, c, d)].push((node(r, c, e), cost));
                    }
                }
            }
            for (d, (rr, cc)) in [
                (r.wrapping_sub(1), c),
                (r, c + 1),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
            ]
            .into_iter()
            .enumerate()
            {
                if rr < n && cc < n {
                    edges[node(r, c, d)].push((node(rr, cc, (d + 2) % 4), 1));
                }
            }
        }
    }
    let m = n / 2;
    let ports = [
        node(0, m, 0),
        node(m, n - 1, 1),
        node(n - 1, m, 2),
        node(m, 0, 3),
    ];
    let mut result = [[0; 4]; 4];
    for (i, &p) in ports.iter().enumerate() {
        let d = shortest(edges.len(), &edges, &[p]);
        for (j, &q) in ports.iter().enumerate() {
            result[i][j] = d[q];
        }
    }
    let answer = if full {
        let starts: Vec<_> = (0..n).map(|r| node(r, 0, 3)).collect();
        let d = shortest(edges.len(), &edges, &starts);
        (0..n)
            .map(|r| d[node(r, n - 1, 1)])
            .min()
            .ok_or("empty grid")?
    } else {
        0
    };
    Ok((result, answer))
}

fn part1(input: &str) -> Result<u64, Box<dyn Error>> {
    let rooms = parse(input)?;
    let mut matrices = HashMap::new();
    for (&name, room) in &rooms {
        matrices.insert(name, base(room)?);
    }
    // Restrict crossings of each recursive room to its central doorway.
    for _ in 0..8 {
        let mut next = HashMap::new();
        for (&name, room) in &rooms {
            next.insert(name, expand(room, &matrices, false)?.0);
        }
        matrices = next;
    }
    let answer = expand(rooms.get(&b'T').ok_or("missing room T")?, &matrices, true)?.1;
    if answer == u64::MAX {
        return Err("no path".into());
    }
    Ok(answer)
}
fn main() -> Result<(), Box<dyn Error>> {
    println!("Part 1: {}", part1(&read_input(12)?)?);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::part1;
    #[test]
    fn example() {
        assert_eq!(
            part1(include_str!("../data/day12/example.txt")).unwrap(),
            19472200
        );
    }
}
