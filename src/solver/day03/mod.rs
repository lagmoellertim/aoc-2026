use std::collections::HashSet;

use itertools::Itertools;

use crate::solver::registry::SolverRouter;

pub fn router() -> SolverRouter {
    let mut router = SolverRouter::new();
    router.add_solver(3, 1, solve_day03_part01_puzzle);
    router.add_solver(3, 2, solve_day03_part02_puzzle);
    router
}

#[derive(Debug)]
struct Map {
    fields: Vec<FieldKind>,
    height: usize,
    width: usize,
}

#[derive(Debug, Clone, Copy)]
enum FieldKind {
    Ground,
    Tree,
}

impl Map {
    fn new(fields: Vec<FieldKind>, width: usize, height: usize) -> Map {
        Map {
            fields,
            width,
            height,
        }
    }

    fn iter_fields(&self) -> impl Iterator<Item = ((usize, usize), FieldKind)> {
        self.fields
            .iter()
            .enumerate()
            .map(|(i, kind)| ((i % self.width, i / self.width), *kind))
    }
}

fn parse_map<'a>(input: &'a str) -> Map {
    let fields = input
        .trim()
        .lines()
        .flat_map(|line| {
            line.trim().chars().map(|c| match c {
                '.' => FieldKind::Ground,
                '#' => FieldKind::Tree,
                _ => panic!(),
            })
        })
        .collect::<Vec<_>>();

    let width = input.trim().lines().next().unwrap().len();
    let height = fields.len() / width;

    Map::new(fields, width, height)
}

fn solve_day03_part01_puzzle(input: &str) -> String {
    let map = parse_map(input);

    let trees = map
        .iter_fields()
        .filter(|(_, kind)| matches!(kind, FieldKind::Tree))
        .map(|(pos, _)| pos)
        .collect::<HashSet<_>>();

    let column_trees = trees.iter().map(|(x, y)| (*x, *y)).into_group_map();

    let mut count: usize = 0;

    for (current_x, current_y) in trees.iter() {
        let Some(other_ys) = column_trees.get(&current_x) else {
            continue;
        };

        for other_y in other_ys {
            if *other_y <= *current_y {
                continue;
            }

            let difference = other_y - current_y;

            if trees.contains(&(current_x + difference, *current_y))
                && trees.contains(&(current_x + difference, current_y + difference))
            {
                count += 1;
            }
        }
    }

    count.to_string()
}

fn solve_day03_part02_puzzle(input: &str) -> String {
    let map = parse_map(input);

    let trees = map
        .iter_fields()
        .filter(|(_, kind)| matches!(kind, FieldKind::Tree))
        .map(|(pos, _)| (pos.0 as i64, pos.1 as i64))
        .collect::<HashSet<_>>();

    let column_trees = trees.iter().map(|(x, y)| (*x, *y)).into_group_map();

    let mut count: usize = 0;

    for (current_x, current_y) in trees.iter() {
        for other_x in 0..=*current_x {
            let Some(other_ys) = column_trees.get(&other_x) else {
                continue;
            };

            for other_y in other_ys {
                if *other_y <= *current_y {
                    continue;
                }

                let x_difference = other_x as i64 - *current_x as i64;
                let y_difference = *other_y as i64 - *current_y as i64;

                let p = (current_x + y_difference, current_y - x_difference);
                let p2 = (p.0 + x_difference, p.1 + y_difference);

                if trees.contains(&p) && trees.contains(&p2) {
                    count += 1;
                }
            }
        }
    }

    count.to_string()
}
