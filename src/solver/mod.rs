use crate::solver::registry::SolverRouter;

pub mod registry;

mod day01;
mod day02;

pub fn router() -> SolverRouter {
    let mut router = SolverRouter::new();
    router.add_router(day01::router());
    router.add_router(day02::router());
    router
}
