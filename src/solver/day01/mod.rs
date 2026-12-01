use std::{cmp::Reverse, collections::HashMap};

use crate::solver::registry::SolverRouter;

pub fn router() -> SolverRouter {
    let mut router = SolverRouter::new();
    router.add_solver(1, 1, solve_day01_part01_puzzle);
    router.add_solver(1, 2, solve_day01_part02_puzzle);
    router
}

enum IdOrdering {
    MostCommon,
    LeastCommon,
}

fn parse_ids(input: &str) -> impl Iterator<Item = i32> {
    input.lines().map(|line| line.parse::<i32>().unwrap())
}

fn select_three_ids_based_on_usage(input: &str, id_ordering: IdOrdering) -> String {
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for id in parse_ids(input) {
        counts.entry(id).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();

    match id_ordering {
        IdOrdering::MostCommon => counts.sort_by_key(|(_, count)| Reverse(*count)),
        IdOrdering::LeastCommon => counts.sort_by_key(|(_, count)| *count),
    }

    counts
        .into_iter()
        .take(3)
        .map(|(id, _)| id)
        .fold(1, |acc, id| acc * id as usize)
        .to_string()
}

fn solve_day01_part01_puzzle(input: &str) -> String {
    select_three_ids_based_on_usage(input, IdOrdering::MostCommon)
}

fn solve_day01_part02_puzzle(input: &str) -> String {
    select_three_ids_based_on_usage(input, IdOrdering::LeastCommon)
}
