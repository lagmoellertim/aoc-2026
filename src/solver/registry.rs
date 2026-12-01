use std::collections::HashMap;

pub type SolverFn = fn(&str) -> String;

pub struct SolverEntry {
    pub day: usize,
    pub part: usize,
    pub solver_fn: SolverFn,
}

#[derive(Default)]
pub struct SolverRouter {
    entries: Vec<SolverEntry>,
    routers: Vec<SolverRouter>,
}

impl SolverRouter {
    pub fn new() -> SolverRouter {
        SolverRouter::default()
    }

    pub fn add_router(&mut self, solver_router: SolverRouter) {
        self.routers.push(solver_router);
    }

    pub fn add_solver(&mut self, day: usize, part: usize, solver_fn: SolverFn) {
        self.entries.push(SolverEntry {
            day,
            part,
            solver_fn,
        });
    }

    pub fn iter_solvers(&self) -> Box<dyn Iterator<Item = &SolverEntry> + '_> {
        Box::new(
            self.entries
                .iter()
                .chain(self.routers.iter().flat_map(|router| router.iter_solvers())),
        )
    }
}

pub struct SolverRegistry {
    solvers: HashMap<usize, HashMap<usize, SolverFn>>,
}

impl SolverRegistry {
    pub fn from_router(router: &SolverRouter) -> SolverRegistry {
        let mut solvers: HashMap<usize, HashMap<usize, SolverFn>> = HashMap::new();

        for solver_entry in router.iter_solvers() {
            solvers
                .entry(solver_entry.day)
                .or_default()
                .insert(solver_entry.part, solver_entry.solver_fn);
        }

        SolverRegistry { solvers }
    }

    pub fn get_available_days(&self) -> Vec<usize> {
        self.solvers.keys().cloned().collect()
    }

    pub fn get_available_parts_for_day(&self, day: usize) -> Vec<usize> {
        let Some(values) = self.solvers.get(&day) else {
            return vec![];
        };

        values.keys().cloned().collect()
    }

    pub fn get_solver_fn(&self, day: usize, part: usize) -> Option<SolverFn> {
        self.solvers.get(&day)?.get(&part).copied()
    }
}
