use ndarray::{Array1, Array2};

fn load_data() -> Array2<u8> {
    let line = std::fs::read_to_string("inputs/day3.txt").expect("");
    let lines = line.split("\n");
    let size = lines.clone().next().unwrap().len();
    let mut data = Array2::<u8>::zeros((size, size));
    for (index, line) in lines.enumerate() {
        data.row_mut(index).assign(&Array1::from_iter(
            line.chars().map(|c| if c == '.' { 0u8 } else { 1u8 }),
        ))
    }
    data
}

pub fn part1() -> u64 {
    let trees = load_data();
    let mut count = 0u64;
    for ((i, j), val) in trees.indexed_iter() {
        if *val == 0 {
            continue;
        }
        for j2 in j + 1..trees.ncols() {
            if trees[(i, j2)] == 0 {
                continue;
            }
            let sqr_size = j2 - j;
            let i2 = i + sqr_size;
            if i2 >= trees.nrows() {
                continue;
            }
            if trees[(i2, j)] == 1 && trees[(i2, j2)] == 1 {
                count += 1;
            }
        }
    }
    count
}
pub fn part2() -> u64 {
    let trees = load_data();
    let mut count = 0u64;
    for ((i1, j1), val) in trees.indexed_iter() {
        if *val == 0 {
            continue;
        }
        for ((i2, j2), val) in trees.indexed_iter() {
            if i2 <= i1 || j2 < j1 || *val == 0 {
                continue;
            }
            let i_jump = i2 - i1;
            let j_jump = j2.wrapping_sub(j1);
            let i3 = i1.wrapping_sub(j_jump);
            let j3 = j1 + i_jump;
            if i3 >= trees.nrows() || j3 >= trees.ncols() || trees[(i3, j3)] == 0 {
                continue;
            }
            let i4 = i2.wrapping_sub(j_jump);
            let j4 = j2 + i_jump;
            if i4 >= trees.nrows() || j4 >= trees.ncols() || trees[(i4, j4)] == 0 {
                continue;
            }
            count += 1
        }
    }
    count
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
        println!("{}", part2())
    }
}
