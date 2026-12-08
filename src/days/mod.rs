pub mod day1;
pub mod day2;

type Solver = fn(&str) -> String;

pub fn get(day: u8) -> Option<(Solver, Solver)> {
    match day {
        1 => Some((day1::part1, day1::part2)),
        2 => Some((day2::part1, day2::part2)),
        _ => None,
    }
}
