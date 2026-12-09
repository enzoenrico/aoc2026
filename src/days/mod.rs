pub mod day1;
pub mod day2;
pub mod day3;

type Solver = fn(&str) -> String;

pub fn get(day: u8) -> Option<(Solver, Solver)> {
    match day {
        1 => Some((day1::part1, day1::part2)),
        2 => Some((day2::part1, day2::part2)),
        3 => Some((day3::part1, day3::part2)),
        _ => None,
    }
}
