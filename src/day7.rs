use derive_more::{Add, Div, Sub};
use ndarray::{Array1, Array2};
use ndarray_linalg::LeastSquaresSvd;
use regex::Regex;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Add, Sub, Div)]
pub struct Coord {
    pub x: i64,
    pub y: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LocationDescription {
    Exact(Coord),
    Relative(Coord, String),
    Between(String, String),
}

use LocationDescription::{Between, Exact, Relative};

fn load_data() -> Vec<(String, LocationDescription)> {
    let all = std::fs::read_to_string("inputs/day7.txt").unwrap();
    let re_exact = Regex::new(r"([A-Z]+) is at ([\d,]+)").unwrap();
    let re_relative = Regex::new(r"([A-Z]+) is ([\d+\-,]+) from ([A-Z]+)").unwrap();
    let re_between = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let mut output = Vec::new();
    output.extend(re_exact.captures_iter(&all).map(|m| {
        let coords: Vec<_> = m[2].split(",").map(|n| n.parse().unwrap()).collect();
        (
            m[1].to_string(),
            Exact(Coord {
                x: coords[0],
                y: coords[1],
            }),
        )
    }));
    output.extend(re_relative.captures_iter(&all).map(|m| {
        let rel_coords: Vec<_> = m[2].split(",").map(|n| n.parse().unwrap()).collect();
        (
            m[1].to_string(),
            Relative(
                Coord {
                    x: rel_coords[0],
                    y: rel_coords[1],
                },
                m[3].to_string(),
            ),
        )
    }));
    output.extend(re_between.captures_iter(&all).map(|m| {
        (
            m[1].to_string(),
            Between(m[2].to_string(), m[3].to_string()),
        )
    }));
    output
}

fn evaluate(
    descriptions: &mut HashMap<String, LocationDescription>,
    target: &str,
) -> Option<Coord> {
    let desc = descriptions.get(target)?.clone();
    let output = match desc {
        Exact(coord) => coord,
        Relative(coord, from) => coord + evaluate(descriptions, &from)?,
        Between(a, b) => {
            let a_coord = evaluate(descriptions, &a)?;
            let b_coord = evaluate(descriptions, &b)?;
            (a_coord + b_coord) / 2
        }
    };
    descriptions.insert(target.to_string(), Exact(output.clone()));
    Some(output)
}

pub fn part1() -> Coord {
    let mut descriptions: HashMap<_, _> = load_data().into_iter().collect();
    evaluate(&mut descriptions, "SHOVEL").unwrap()
}

pub fn part2() -> Coord {
    let descriptions = load_data();
    let mut all_names = HashSet::new();
    for (name, desc) in descriptions.iter() {
        all_names.insert(name);
        match desc {
            Exact(_) => (),
            Relative(_, name) => {
                all_names.insert(name);
            }
            Between(a, b) => {
                all_names.insert(a);
                all_names.insert(b);
            }
        }
    }
    let idx_to_name: Vec<_> = all_names.into_iter().cloned().collect();
    let name_to_idx: HashMap<_, _> = idx_to_name
        .iter()
        .enumerate()
        .map(|(idx, name)| (name.clone(), idx))
        .collect();
    let n_vars = name_to_idx.len() * 2;
    let n_eqs = descriptions.len() * 2;
    let mut sys: Array2<f64> = Array2::default((n_eqs, n_vars));
    let mut rhs: Array1<f64> = Array1::default(n_eqs);
    let set_coef = |eq_idx, var_idx, coef, sys: &mut Array2<f64>| {
        sys[(2 * eq_idx, 2 * var_idx)] = coef as f64;
        sys[(2 * eq_idx + 1, 2 * var_idx + 1)] = coef as f64;
    };
    let set_rhs = |eq_idx, coords: &Coord, rhs: &mut Array1<f64>| {
        rhs[2 * eq_idx] = coords.x as f64;
        rhs[2 * eq_idx + 1] = coords.y as f64;
    };
    for (eq_idx, (name, desc)) in descriptions.into_iter().enumerate() {
        let var_idx = name_to_idx[&name];
        match desc {
            Exact(coord) => {
                set_coef(eq_idx, var_idx, 1, &mut sys);
                set_rhs(eq_idx, &coord, &mut rhs);
            }
            Relative(coord, other) => {
                let other_var_idx = name_to_idx[&other];
                set_coef(eq_idx, var_idx, 1, &mut sys);
                set_coef(eq_idx, other_var_idx, -1, &mut sys);
                set_rhs(eq_idx, &coord, &mut rhs);
            }
            Between(a, b) => {
                let var_a_idx = name_to_idx[&a];
                let var_b_idx = name_to_idx[&b];
                set_coef(eq_idx, var_idx, 2, &mut sys);
                set_coef(eq_idx, var_a_idx, -1, &mut sys);
                set_coef(eq_idx, var_b_idx, -1, &mut sys);
            }
        }
    }
    let result = sys.least_squares(&rhs).unwrap();
    let sol = result.solution;
    let x = sol[2 * name_to_idx["X"]];
    let y = sol[2 * name_to_idx["X"] + 1];
    Coord {
        x: x.round() as i64,
        y: y.round() as i64,
    }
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
