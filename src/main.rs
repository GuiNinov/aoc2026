mod days;

use std::{env, fs};

use days::{day01, day02, day03, day04, day05, day06, day07, day08};

fn read_input(day: u32) -> String {
    let path = format!(
        "{}/src/days/day{:02}/input.txt",
        env!("CARGO_MANIFEST_DIR"),
        day
    );
    fs::read_to_string(&path).unwrap_or_else(|_| panic!("could not read {path}"))
}

fn main() {
    let day: u32 = match env::args().nth(1) {
        Some(arg) => arg.parse().expect("day must be a number"),
        None => 1,
    };

    let input = read_input(day);

    match day {
        1 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 01 part 1: {}", day01::part1(lines.clone()));
            println!("day 01 part 2: {}", day01::part2(lines));
        }
        2 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("{}", lines[0]);
            println!("day 02 part 1: {}", day02::part1(lines[0]));
            println!("day 02 part 2: {}", day02::part2(lines[0]));
        }
        3 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 03 part 1: {}", day03::part1(lines.clone()));
            println!("day 03 part 2: {}", day03::part2(lines));
        }
        4 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 04 part 1: {}", day04::part1(lines.clone()));
            println!("day 04 part 2: {}", day04::part2(lines));
        }
        5 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 05 part 1: {}", day05::part1(lines.clone()));
            println!("day 05 part 2: {}", day05::part2(lines));
        }
        6 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 06 part 1: {}", day06::part1(lines.clone()));
            println!("day 06 part 2: {}", day06::part2(lines));
        }
        7 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 07 part 1: {}", day07::part1(lines.clone()));
            println!("day 07 part 2: {}", day07::part2(lines));
        }
        8 => {
            let lines: Vec<&str> = input.lines().collect();
            println!("day 08 part 1: {}", day08::part1(lines.clone()));
            println!("day 08 part 2: {}", day08::part2(lines));
        }
        _ => panic!("day {day} not implemented"),
    }
}
