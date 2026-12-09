mod days;

fn main() {
    let day: u8 = std::env::args()
        .nth(1)
        .expect("usage: cargo run -- <day>")
        .parse()
        .expect("day must be a number");

    let (part1, part2, part3) = days::get(day).expect("day not implemented");
    let input =
        std::fs::read_to_string(format!("inputs/day{day}.txt")).expect("missing input file");

    //println!("Part 1: {}", part1(&input));
    //println!("Part 2: {}", part2(&input));
    println!("Part 3: {}", part3(&input));
}
