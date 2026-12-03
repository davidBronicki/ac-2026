use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn lights_to_ints(lights: String) -> Result<Vec<i8>, String> {
    let cmap = HashMap::from([
        ('r', 0i8),
        ('o', 1i8),
        ('y', 2i8),
        ('g', 3i8),
        ('b', 4i8),
        ('v', 5i8),
    ]);
    Ok(lights
        .chars()
        .map(|c| cmap.get(&c).ok_or("cmap key error").cloned())
        .collect::<Result<Vec<_>, _>>()?)
}

fn load_data(path: &str) -> Result<Vec<i8>, String> {
    let line = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    lights_to_ints(line)
}

fn part1_work(spots: Vec<i8>) -> u64 {
    let mut dist = 0i64;
    for there in spots {
        let jump = (there as i64 - dist).rem_euclid(6);
        dist += if jump == 0 { 6 } else { jump };
    }
    dist as u64
}

fn part1() -> Result<u64, String> {
    Ok(part1_work(load_data("day2.txt")?))
}

fn part2() -> Result<u64, String> {
    let mut spots: Vec<_> = load_data("day2.txt")?
        .into_iter()
        .map(|e| if e == 0 { 6 } else { e })
        .collect();
    spots.sort();
    let spots: Vec<_> = spots.into_iter().rev().map(|e| e.rem_euclid(6)).collect();
    Ok(part1_work(spots))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_load_data() -> Result<(), String> {
        let result = load_data("day2.txt")?;
        println!("{:?}", result);
        Ok(())
    }
    #[test]
    fn test_part1_unit1() -> Result<(), String> {
        Ok(println!(
            "{}",
            part1_work(lights_to_ints("obbvb".to_string())?)
        ))
    }
    #[test]
    fn test_part1() -> Result<(), String> {
        Ok(println!("{}", part1()?))
    }
    #[test]
    fn test_part2() -> Result<(), String> {
        Ok(println!("{}", part2()?))
    }
}
