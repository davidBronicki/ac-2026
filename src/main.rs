mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;

macro_rules! print_time {
    ($day:ident, $part:ident) => {
        let start = std::time::Instant::now();
        let result = $day::$part();
        let elapsed = start.elapsed();
        println!(
            "{} {} ({:?}) = {:?}",
            stringify!($day),
            stringify!($part),
            elapsed,
            result,
        );
    };
}

fn main() {
    print_time!(day1, part1);
    print_time!(day1, part2);
    print_time!(day2, part1);
    print_time!(day2, part2);
    print_time!(day3, part1);
    print_time!(day3, part2);
    print_time!(day4, part1);
    print_time!(day4, part2);
    print_time!(day5, part1);
    print_time!(day5, part2);
    print_time!(day6, part1);
    print_time!(day6, part2);
    print_time!(day7, part1);
    print_time!(day7, part2);
    print_time!(day8, part1);
    print_time!(day8, part2);
}
