mod days;

use std::fs;

use days::day01;

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/days/day01/input.txt");
    let input = fs::read_to_string(path).expect("could not read src/days/day01/input.txt");

    println!("day 01 part 1: {}", day01::part1(input.lines().collect()));
    println!("day 01 part 2: {}", day01::part2(input.lines().collect()));
}
