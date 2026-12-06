use std::collections::{HashMap, VecDeque};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
struct Light(u32);

type Grid = HashMap<Light, Vec<Light>>;

fn wires(grid: &Grid, light: &Light) -> usize {
    match grid.get(light) {
        None => 0,
        Some(v) => v.len(),
    }
}

fn parse_grid(input: &[&str]) -> Option<Grid> {
    let mut grid = Grid::new();
    for &connections in input {
        if let Some((from, tos)) = connections.split_once('-') {
            let from = Light(from.parse().ok()?);

            for to in tos.split(',').filter_map(|e| e.parse().ok().map(Light)) {
                let from_entry = grid.entry(from).or_default();
                if !from_entry.contains(&to) {
                    from_entry.push(to)
                }

                let to_entry = grid.entry(to).or_default();
                if !to_entry.contains(&from) {
                    to_entry.push(from)
                }
            }
        }
    }
    Some(grid)
}

fn bfs_distances<'a>(grid: &'a Grid, start: &'a Light) -> HashMap<&'a Light, usize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut q = VecDeque::from([start]);

    while let Some(l) = q.pop_front() {
        let d = dist[l];
        for next in &grid[l] {
            if !dist.contains_key(next) {
                dist.insert(next, d + 1);
                q.push_back(next);
            }
        }
    }
    dist
}

#[aoc(day6, part1)]
fn part1(input: &[&str]) -> u32 {
    let grid: Grid = parse_grid(input).unwrap();
    let start = grid.keys().find(|&l| wires(&grid, l) == 2).unwrap();

    //        N - 1
    //       s-----a
    //       |\ = /
    //   :)  | \ /
    //       |= c
    //       | /
    //       |/
    //       a
    let dist_from_start = bfs_distances(&grid, start);

    let (&adj_corner, &half) = dist_from_start
        .iter()
        .filter(|&(&l, _)| l != start && wires(&grid, l) == 2)
        .min_by_key(|&(_, &d)| d)
        .unwrap();

    let dist_from_adj = bfs_distances(&grid, adj_corner);

    grid.keys()
        .find(|&l| dist_from_start[l] == half && dist_from_adj[l] == half)
        .unwrap()
        .0
}

#[aoc(day6, part2)]
fn part2(_input: &str) -> u32 {
    0
}
