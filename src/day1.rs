use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn load_data(path: &str) -> io::Result<Vec<u64>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut output: Vec<u64> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        output.push(line.parse().unwrap());
    }
    Ok(output)
}

fn sorted_counts() -> Result<Vec<(u64, u64)>, String> {
    let data = load_data("inputs/day1.txt").map_err(|e| e.to_string())?;

    let mut counts: HashMap<u64, u64> = HashMap::new();
    for id in data {
        if counts.contains_key(&id) {
            *counts.get_mut(&id).unwrap() += 1;
        } else {
            counts.insert(id, 1);
        }
    }
    let mut counts: Vec<(u64, u64)> = counts.iter().map(|(a, b)| (a.clone(), b.clone())).collect();
    counts.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(counts)
}

pub fn part1() -> Result<u64, String> {
    let counts = sorted_counts()?;
    Ok(counts.iter().rev().take(3).map(|item| item.0).product())
}

pub fn part2() -> Result<u64, String> {
    let counts = sorted_counts()?;
    Ok(counts.iter().take(3).map(|item| item.0).product())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_day1_load_data() -> io::Result<()> {
        let _result = load_data("inputs/day1.txt")?;
        Ok(())
    }
    #[test]
    fn test_day1_part1() -> Result<(), String> {
        Ok(println!("{}", part1()?))
    }
    #[test]
    fn test_day1_part2() -> Result<(), String> {
        Ok(println!("{}", part2()?))
    }
}
