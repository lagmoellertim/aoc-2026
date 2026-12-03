use std::{
    collections::{HashMap, hash_map::Entry},
    str::Chars,
};

use itertools::Itertools;

use crate::solver::registry::SolverRouter;

pub fn router() -> SolverRouter {
    let mut router = SolverRouter::new();
    router.add_solver(2, 1, solve_day02_part01_puzzle);
    router.add_solver(2, 2, solve_day02_part02_puzzle);
    router
}

fn parse_program<'a>(input: &'a str) -> Chars<'a> {
    input.lines().next().unwrap().chars()
}

struct DistanceFinder(HashMap<char, usize>);

impl DistanceFinder {
    fn new() -> DistanceFinder {
        DistanceFinder(
            "roygbv"
                .chars()
                .enumerate()
                .map(|(pos, c)| (c, pos))
                .collect(),
        )
    }

    fn get_distance(&self, current_char: char, target_char: char) -> usize {
        let current_idx = self.0.get(&current_char).unwrap();
        let target_idx = self.0.get(&target_char).unwrap();

        let len = self.0.len();

        if target_idx > current_idx {
            *target_idx - *current_idx
        } else if target_idx == current_idx {
            len
        } else {
            (len - *current_idx) + *target_idx
        }
    }
}

fn solve_day02_part01_puzzle(input: &str) -> String {
    let distance_finder = DistanceFinder::new();
    let mut sum = 0;
    let mut current_color = 'r';

    for next_color in parse_program(input) {
        sum += distance_finder.get_distance(current_color, next_color);
        current_color = next_color;
    }

    sum.to_string()
}

fn solve_day02_part02_puzzle(input: &str) -> String {
    let distance_finder = DistanceFinder::new();
    let mut sum = 0;
    let mut current_color = 'r';

    let mut available_program_chars = parse_program(input).counts();
    let mut program: Vec<char> = vec![];

    while !available_program_chars.is_empty() {
        let mut best: Option<(usize, char)> = None;

        for next_color in available_program_chars.keys() {
            let distance = distance_finder.get_distance(current_color, *next_color);

            if best.is_none_or(|(best_distance, _)| best_distance < distance) {
                best = Some((distance, *next_color))
            }
        }

        let (best_distance, best_color) = best.unwrap();

        current_color = best_color;
        program.push(best_color);
        sum += best_distance;

        if let Entry::Occupied(mut entry) = available_program_chars.entry(best_color) {
            *entry.get_mut() -= 1;
            if *entry.get() == 0 {
                entry.remove();
            }
        }
    }

    sum.to_string()
}
