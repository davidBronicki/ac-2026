use ndarray::{Array1, Array2};

fn load_data() -> Vec<String> {
    let all = std::fs::read_to_string("inputs/day4.txt").expect("");
    all.split("\n").map(|s| s.to_string()).collect()
}

fn reduce_elements(a: char, b: char) -> Option<char> {
    if a == '?' {
        Some(b)
    } else if b == '?' || a == b {
        Some(a)
    } else {
        None
    }
}

fn optimal_instructions(pattern: &str) -> u64 {
    'candidates: for candidate_size in 1..pattern.len() {
        let mut instruction_set: Vec<_> = "?".repeat(candidate_size).chars().collect();
        for (i, c) in pattern.chars().enumerate() {
            let instruction_index = i % candidate_size;
            if let Some(new_instruction) = reduce_elements(instruction_set[instruction_index], c) {
                instruction_set[instruction_index] = new_instruction;
            } else {
                continue 'candidates;
            }
        }
        return candidate_size as u64;
    }
    pattern.len() as u64
}

fn part1() -> u64 {
    let mut output = 0;
    for pattern in load_data() {
        output += optimal_instructions(&pattern);
    }
    output
}

fn part2() -> u64 {
    optimal_instructions(&load_data().join(""))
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
