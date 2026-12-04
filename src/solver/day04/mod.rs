use std::collections::HashMap;

use crate::solver::registry::SolverRouter;

pub fn router() -> SolverRouter {
    let mut router = SolverRouter::new();
    router.add_solver(4, 1, solve_day04_part01_puzzle);
    router.add_solver(4, 2, solve_day04_part02_puzzle);
    router
}

fn solve_day04_part01_puzzle(input: &str) -> String {
    parse_barcodes_task_1(input)
        .map(|barcode| get_min_number_of_instructions(&barcode))
        .sum::<usize>()
        .to_string()
}

fn solve_day04_part02_puzzle(input: &str) -> String {
    get_min_number_of_instructions(&parse_barcode_task_2(input)).to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

#[derive(Debug)]
struct Barcode(Vec<Option<Color>>);

fn parse_barcode_color(c: char) -> Option<Color> {
    match c {
        'r' => Some(Color::Red),
        'o' => Some(Color::Orange),
        'y' => Some(Color::Yellow),
        'g' => Some(Color::Green),
        'b' => Some(Color::Blue),
        'v' => Some(Color::Violet),
        '?' => None,
        _ => panic!(),
    }
}

fn parse_barcodes_task_1<'a>(input: &'a str) -> impl Iterator<Item = Barcode> {
    input
        .trim()
        .lines()
        .map(|line| Barcode(line.trim().chars().map(parse_barcode_color).collect()))
}

fn parse_barcode_task_2<'a>(input: &'a str) -> Barcode {
    Barcode(
        input
            .trim()
            .lines()
            .flat_map(|line| line.trim().chars().map(parse_barcode_color))
            .collect::<Vec<_>>(),
    )
}

fn get_constraints(barcode: &Barcode) -> Vec<(usize, Color)> {
    barcode
        .0
        .iter()
        .enumerate()
        .filter_map(|(i, color_option)| Some((i, (*color_option)?)))
        .collect()
}

fn is_possible_with_n_instructions(constraints: &[(usize, Color)], n: usize) -> bool {
    let mut color_map: HashMap<usize, Color> = HashMap::new();

    for (pos, color) in constraints.iter() {
        if color_map.entry(pos % n).or_insert(*color) != color {
            return false;
        }
    }

    true
}

fn get_min_number_of_instructions(barcode: &Barcode) -> usize {
    let constraints = get_constraints(&barcode);

    (1..=barcode.0.len())
        .filter(|instruction_count| {
            is_possible_with_n_instructions(&constraints, *instruction_count)
        })
        .next()
        .unwrap()
}
