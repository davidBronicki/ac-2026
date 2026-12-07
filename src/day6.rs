use ndarray::Array2;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};

fn load_data() -> HashMap<u64, Vec<u64>> {
    let file = std::fs::File::open("inputs/day6.txt").unwrap();
    let reader = BufReader::new(file);

    let mut output = HashMap::new();
    for line in reader.lines() {
        let line = line.unwrap();
        let [key, value] = &line.split("-").collect::<Vec<_>>()[..] else {
            panic!("Failed to unpack split of {line:?} into 2 bins")
        };
        let key = key.parse().unwrap();
        let values = value.split(",").map(|e| e.parse().unwrap()).collect();
        output.insert(key, values);
    }
    output
}

fn continue_edge(graph: &HashMap<u64, HashSet<u64>>, first: u64, second: u64, edge: &mut Vec<u64>) {
    let adj_list = &graph[&second];
    if adj_list.len() == 2 {
        return;
    }
    for adj in adj_list {
        if graph[adj].len() < 4 && *adj != first {
            edge.push(*adj);
            return continue_edge(graph, second, *adj, edge);
        }
    }
}

fn get_edge(graph: &HashMap<u64, HashSet<u64>>, first: u64, second: u64) -> Vec<u64> {
    let mut output = vec![first, second];
    continue_edge(graph, first, second, &mut output);
    output
}

fn fill_top_and_left(graph: &HashMap<u64, HashSet<u64>>, grid: &mut Array2<u64>) {
    // Find a corner
    let mut corners = Vec::new();
    for (key, values) in graph.iter() {
        if values.len() == 2 {
            corners.push(*key);
        }
    }
    let corners = corners;

    let first_corner = corners[0];
    let [top_side_second, left_side_second] =
        graph[&first_corner].iter().cloned().collect::<Vec<_>>()[..]
    else {
        panic!("first corner adj unpack failed.")
    };
    let top_side = get_edge(&graph, first_corner, top_side_second);
    grid.row_mut(0)
        .assign(&ndarray::ArrayView1::from(&top_side));
    let left_side = get_edge(&graph, first_corner, left_side_second);
    grid.column_mut(0)
        .assign(&ndarray::ArrayView1::from(&left_side));
}

fn fill_row(graph: &HashMap<u64, HashSet<u64>>, grid: &mut Array2<u64>, row_index: usize) {
    for col_index in 1..grid.ncols() {
        let left_adj = &graph[&grid[(row_index, col_index - 1)]];
        let up_adj = &graph[&grid[(row_index - 1, col_index)]];
        let common = left_adj & up_adj;
        let up_left = grid[(row_index - 1, col_index - 1)];
        let new = common
            .into_iter()
            .filter(|e| *e != up_left)
            .next()
            .expect("Failed to get viable candidate from set intersection");
        *grid.get_mut((row_index, col_index)).unwrap() = new;
    }
}

fn prepare_grid() -> Array2<u64> {
    // Change the key from Vec to Set
    let temp_mapping: HashMap<_, HashSet<_>> = load_data()
        .into_iter()
        .map(|(key, values)| (key, values.into_iter().collect()))
        .collect();
    // Insert more entries to make the graph non-directional
    let mut mapping: HashMap<u64, HashSet<u64>> = HashMap::new();
    for (key, values) in temp_mapping.into_iter() {
        for val in values.iter() {
            mapping.entry(*val).or_default().insert(key);
        }
        mapping.entry(key).or_default().extend(values);
    }
    // No longer mutating
    let graph = mapping;

    let side_length = (graph.len() as f64).sqrt() as usize;
    let mut grid: Array2<u64> = Array2::default((side_length, side_length));

    fill_top_and_left(&graph, &mut grid);

    for row_index in 1..grid.nrows() {
        fill_row(&graph, &mut grid, row_index);
    }
    grid
}

pub fn part1() -> u64 {
    let grid = prepare_grid();
    *grid.get((grid.nrows() / 2, grid.ncols() / 2)).unwrap()
}

fn locate_id(grid: &Array2<u64>, id: u64) -> (usize, usize) {
    for (idx, that_id) in grid.indexed_iter() {
        if id == *that_id {
            return idx;
        }
    }
    panic!("Unable to find id {id}");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct D4Op {
    rot90: bool,
    rot180: bool,
    flipx: bool,
}

impl D4Op {
    fn from_gen_powers(rot90_power: u64, flipx_power: u64) -> Self {
        Self {
            rot90: rot90_power % 2 == 1,
            rot180: rot90_power % 4 >= 2,
            flipx: flipx_power % 2 == 1,
        }
    }

    fn apply(&self, mut idx: (usize, usize), modulus: usize) -> (usize, usize) {
        let rot90_map = |(a, b)| (b, modulus - a);
        let rot180_map = |x| rot90_map(rot90_map(x));
        let flipx_map = |(a, b)| (modulus - a, b);

        if self.rot90 {
            idx = rot90_map(idx);
        }
        if self.rot180 {
            idx = rot180_map(idx);
        }
        if self.flipx {
            idx = flipx_map(idx);
        }
        idx
    }
    fn apply_signed(&self, mut idx: (isize, isize)) -> (isize, isize) {
        let rot90_map = |(a, b): (isize, isize)| (b, -a);
        let rot180_map = |x| rot90_map(rot90_map(x));
        let flipx_map = |(a, b): (isize, isize)| (-a, b);

        if self.rot90 {
            idx = rot90_map(idx);
        }
        if self.rot180 {
            idx = rot180_map(idx);
        }
        if self.flipx {
            idx = flipx_map(idx);
        }
        idx
    }
}

pub fn part2() -> (usize, usize) {
    let grid = prepare_grid();

    let idx1 = locate_id(&grid, 1);
    let idx2 = locate_id(&grid, 2);
    let idx3 = locate_id(&grid, 3);
    let d1 = (
        idx2.0 as isize - idx1.0 as isize,
        idx2.1 as isize - idx1.1 as isize,
    );
    let d2 = (
        idx3.0 as isize - idx1.0 as isize,
        idx3.1 as isize - idx1.1 as isize,
    );
    let required_idx1 = (47usize, 30usize);
    let required_d1 = (29isize - 47isize, 59isize - 30isize);
    let required_d2 = (56isize - 47isize, 35isize - 30isize);

    for flip in 0..2u64 {
        for rot in 0..4u64 {
            let op = D4Op::from_gen_powers(rot, flip);
            if op.apply_signed(d1) != required_d1 {
                continue;
            }
            if op.apply_signed(d2) != required_d2 {
                continue;
            }
            let actual_idx1 = op.apply(idx1, grid.ncols());
            let offset = (
                required_idx1.0 - actual_idx1.0,
                required_idx1.1 - actual_idx1.1,
            );
            let (a, b) = op.apply(locate_id(&grid, 2026), grid.ncols());
            let a = a + offset.0;
            let b = b + offset.1;
            return (a, b);
        }
    }
    panic!("Failed to find an appropriate op.");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_load_data() {
        let result = load_data();
        println!("{:?}", result);
    }
    #[test]
    fn test_part1() {
        println!("{}", part1())
    }
    #[test]
    fn test_part2() {
        println!("{:?}", part2())
    }
}
