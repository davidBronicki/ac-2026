use std::collections::HashSet;

fn load_data() -> Vec<String> {
    let all = std::fs::read_to_string("inputs/day5.txt").expect("");
    all.split(" ")
        .map(|s| s[1..s.len() - 1].to_string())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Pure(u64),
    Replace(char, char),
    Mult(u64),
    Div(u64),
    Oct,
    Backspace,
}

impl Op {
    fn from_str(button: String) -> Self {
        if button == "oct" {
            Op::Oct
        } else if button == "bksp" {
            Op::Backspace
        } else if button.chars().next() == Some('*') {
            Op::Mult(
                button[1..]
                    .parse()
                    .expect(&format!("Bad * handling of {button}")),
            )
        } else if button.chars().next() == Some('/') {
            Op::Div(
                button[1..]
                    .parse()
                    .expect(&format!("Bad / handling of {button}")),
            )
        } else if let Ok(n) = button.parse::<u64>() {
            Op::Pure(n)
        } else {
            let items: Vec<_> = button
                .split("->")
                .map(|s| {
                    s.chars()
                        .next()
                        .expect(&format!("bad split parsing of {button}"))
                })
                .collect();
            Op::Replace(
                *items
                    .get(0)
                    .expect(&format!("Bad replace key from {button}")),
                *items
                    .get(1)
                    .expect(&format!("Bad replace value from {button}")),
            )
        }
    }
    fn apply(self, num: u64) -> u64 {
        match self {
            Op::Pure(n) => 10 * num + n,
            Op::Mult(n) => num * n,
            Op::Div(n) => num / n,
            Op::Backspace => num / 10,
            Op::Oct => format!("{num:o}")
                .parse()
                .expect(&format!("Failed to parse oct repr of {num}")),
            Op::Replace(a, b) => {
                let mut vec_repr: Vec<_> = num.to_string().chars().collect();
                for c in &mut vec_repr {
                    if *c == a {
                        *c = b;
                    }
                }
                vec_repr
                    .into_iter()
                    .collect::<String>()
                    .parse()
                    .expect(&format!("Failed to parse {num:?} to u64"))
            }
        }
    }
}

pub fn part1() -> u64 {
    let ops: Vec<_> = load_data().into_iter().map(Op::from_str).collect();
    let mut found = HashSet::new();
    found.insert(0u64);
    for _ in 0..3 {
        let mut additional = HashSet::new();
        for existing in &found {
            for op in &ops {
                additional.insert(op.apply(*existing));
            }
        }
        found.extend(additional);
    }
    found.iter().sum()
}

pub fn part2() -> u64 {
    let ops: Vec<_> = load_data().into_iter().map(Op::from_str).collect();
    let mut prev_found = HashSet::new();
    let mut next_found = HashSet::new();
    next_found.insert(0u64);
    while prev_found != next_found {
        std::mem::swap(&mut prev_found, &mut next_found);
        for existing in &prev_found {
            for op in &ops {
                let new_val = op.apply(*existing);
                if new_val < 10000 {
                    next_found.insert(new_val);
                }
            }
        }
    }
    next_found.iter().sum()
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
    fn test_op() {
        assert_eq!(Op::Pure(5).apply(0), 5);
        assert_eq!(Op::Pure(5).apply(1), 15);
        assert_eq!(Op::Pure(5).apply(52), 525);
        assert_eq!(Op::Mult(7).apply(0), 0);
        assert_eq!(Op::Mult(7).apply(5), 35);
        assert_eq!(Op::Div(3).apply(0), 0);
        assert_eq!(Op::Div(3).apply(2), 0);
        assert_eq!(Op::Div(3).apply(15), 5);
        assert_eq!(Op::Div(3).apply(16), 5);
        assert_eq!(Op::Oct.apply(123), 173);
        assert_eq!(Op::Oct.apply(173), 255);
        assert_eq!(Op::Backspace.apply(26), 2);
        assert_eq!(Op::Backspace.apply(2), 0);
        assert_eq!(Op::Backspace.apply(0), 0);
        assert_eq!(Op::Replace('1', '9').apply(0), 0);
        assert_eq!(Op::Replace('1', '9').apply(1), 9);
        assert_eq!(Op::Replace('1', '9').apply(9), 9);
        assert_eq!(Op::Replace('1', '9').apply(5), 5);
        assert_eq!(Op::Replace('1', '9').apply(19), 99);
        assert_eq!(Op::Replace('1', '9').apply(3181), 3989);

        assert_eq!(Op::from_str("1->9".into()), Op::Replace('1', '9'));
        assert_eq!(Op::from_str("5".into()), Op::Pure(5));
        assert_eq!(Op::from_str("/3".into()), Op::Div(3));
        assert_eq!(Op::from_str("*3".into()), Op::Mult(3));
        assert_eq!(Op::from_str("oct".into()), Op::Oct);
        assert_eq!(Op::from_str("bksp".into()), Op::Backspace);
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
