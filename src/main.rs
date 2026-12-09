mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;

fn main() {
    println!("day1 p1: {}", day1::part1().unwrap());
    println!("day1 p2: {}", day1::part2().unwrap());
    println!("day2 p1: {}", day2::part1().unwrap());
    println!("day2 p2: {}", day2::part2().unwrap());
    println!("day3 p1: {}", day3::part1());
    println!("day3 p2: {}", day3::part2());
    println!("day4 p1: {}", day4::part1());
    println!("day4 p2: {}", day4::part2());
    println!("day5 p1: {}", day5::part1());
    println!("day5 p2: {}", day5::part2());
    println!("day6 p1: {}", day6::part1());
    println!("day6 p2: {:?}", day6::part2());
    println!("day7 p1: {:?}", day7::part1());
    println!("day7 p2: {:?}", day7::part2());
    println!("day8 p1: {}", day8::part1());
    println!("day8 p2: {}", day8::part2());
}
