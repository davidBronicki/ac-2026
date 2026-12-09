#[derive(Debug)]
struct ProblemSpec {
    pub seed: String,
    pub start: usize,
    pub length: usize,
}

fn load_data() -> ProblemSpec {
    let all = std::fs::read_to_string("inputs/day8.txt").unwrap();
    let lines: Vec<_> = all.split("\n").map(String::from).collect();
    ProblemSpec {
        seed: lines[0].split(" ").last().unwrap().to_string(),
        start: lines[1].split(" ").last().unwrap().parse().unwrap(),
        length: lines[2].split(" ").last().unwrap().parse().unwrap(),
    }
}

fn extend(seed: String, iteration: usize) -> String {
    let extension: String = seed[iteration - 1..2 * iteration - 1]
        .chars()
        .rev()
        .collect();
    seed + &extension
}

fn run_part1(problem: ProblemSpec) -> String {
    let ProblemSpec {
        seed,
        start,
        length,
    } = problem;
    let mut seed = seed;
    let mut iteration = 1;
    while seed.len() < start + length {
        seed = extend(seed, iteration);
        iteration += 1
    }
    seed[start - 1..start - 1 + length].to_string()
}

pub fn part1() -> String {
    run_part1(load_data())
}

fn get_seed_source(seed_size: usize, position: usize) -> usize {
    if position < seed_size {
        return position;
    }
    let extension_position = position - seed_size;
    // new extensions come in blocks of n which results in triangle number
    // strides `total = n (n + 1) / 2`.
    // So 0 = n^2 + n - 2 total
    let n = -0.5 + f64::sqrt(1.0 + 8.0 * (extension_position + 1) as f64) / 2.0;
    let n = f64::ceil(n) as usize;

    // make sure we're in the right block
    let block_top = n * (n + 1) / 2;
    let block_bot = n * (n - 1) / 2;
    assert!(
        extension_position >= block_bot,
        "{extension_position} >= {block_bot} is not true. n={n}"
    );
    assert!(
        extension_position < block_top,
        "{extension_position} < {block_top} is not true. n={n}"
    );

    // The block was added in reverse order, so the position is from block_top
    let block_position = block_top - extension_position - 1;

    // Get where this position was sourced from in the most recent block copy
    let source_position = n - 1 + block_position;

    // Recursively track back to the seed
    get_seed_source(seed_size, source_position)
}

pub fn part2() -> String {
    let ProblemSpec {
        seed,
        start,
        length,
    } = load_data();
    let start = start + 100000000000000;
    let seed_vec: Vec<_> = seed.chars().collect();
    (start - 1..start - 1 + length)
        .map(|i| seed_vec[get_seed_source(seed.len(), i)])
        .collect()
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
        println!("{:?}", part1())
    }
    #[test]
    fn test_part2() {
        println!("{:?}", part2())
    }
}
