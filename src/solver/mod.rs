use crate::solver::registry::SolverRouter;

pub mod registry;

mod day01;
mod day02;
mod day03;
mod day04;

pub fn router() -> SolverRouter {
    let mut router = SolverRouter::new();
    router.add_router(day01::router());
    router.add_router(day02::router());
    router.add_router(day03::router());
    router.add_router(day04::router());
    router
}
