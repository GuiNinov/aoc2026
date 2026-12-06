use std::{collections::HashSet, str::FromStr};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Commands {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl FromStr for Commands {
    type Err = String;

    fn from_str(token: &str) -> Result<Self, Self::Err> {
        let inner = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or(format!("token without brackets: {token}"))?;

        match inner {
            "oct" => Ok(Commands::Oct),
            "bksp" => Ok(Commands::Bksp),
            _ => {
                if let Some((a, b)) = inner.split_once("->") {
                    Ok(Commands::Replace(parse_number(a)?, parse_number(b)?))
                } else if let Some(n) = inner.strip_prefix('*') {
                    Ok(Commands::Multiply(parse_number(n)?))
                } else if let Some(n) = inner.strip_prefix('/') {
                    Ok(Commands::Divide(parse_number(n)?))
                } else {
                    Ok(Commands::Append(parse_number(inner)?))
                }
            }
        }
    }
}

impl Commands {
    fn apply(&self, value: usize) -> usize {
        match self {
            Commands::Append(n) => append(value, *n),
            Commands::Multiply(n) => multiply(value, *n),
            Commands::Divide(n) => divide(value, *n),
            Commands::Replace(a, b) => replace_a_by_b(value, *a, *b),
            Commands::Oct => octal_fmt(value),
            Commands::Bksp => bksp(value),
        }
    }
}

fn bksp(value: usize) -> usize {
    let ditits_amount = value.to_string().chars().count();

    if ditits_amount == 1 {
        return 0;
    }

    value / 10
}

fn octal_fmt(value: usize) -> usize {
    format!("{value:o}")
        .parse()
        .expect("error while converting into octal")
}

fn replace_a_by_b(value: usize, a: usize, b: usize) -> usize {
    value
        .to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse()
        .expect("error while replacing digits")
}

fn append(value: usize, n: usize) -> usize {
    format!("{value}{n}")
        .parse()
        .expect("error while appending digits")
}

fn multiply(value: usize, n: usize) -> usize {
    value * n
}

fn divide(value: usize, n: usize) -> usize {
    value / n
}

fn parse_number(text: &str) -> Result<usize, String> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn parse_str(text: &str) -> Vec<Commands> {
    text.split_whitespace()
        .map(|token| token.parse().unwrap())
        .collect()
}

fn multiply_commands_list(list: Vec<Commands>, by: usize) -> Vec<Commands> {
    let mut result = Vec::new();

    for command in list {
        for _ in 0..by {
            result.push(command);
        }
    }

    result
}

fn permutate_commands(list: Vec<Commands>, take_by: usize) -> Vec<Vec<Commands>> {
    let mut result = Vec::new();

    for i in 0..list.len() {
        let mut rest = list.clone();
        let picked = rest.remove(i);

        for mut tail in permutate_commands(rest, take_by - 1) {
            tail.insert(0, picked);
            result.push(tail);
        }
    }

    result
}

pub fn part1(input: Vec<&str>) -> usize {
    let commands = parse_str(input[0]);
    let mut values: HashSet<usize> = HashSet::new();

    let all_possible_commands: Vec<Vec<Commands>> =
        permutate_commands(multiply_commands_list(commands, 3), 3);

    for sequence in all_possible_commands {
        let value = sequence
            .iter()
            .fold(0, |value, command| command.apply(value));
        values.insert(value);
    }

    values.iter().sum()
}

pub fn cap_number_by_four_digits(prev: usize, new: usize) -> usize {
    if new.to_string().chars().count() > 4 {
        return prev;
    }
    new
}

pub fn part2(input: Vec<&str>) -> usize {
    let commands = parse_str(input[0]);

    let mut reachable_values: HashSet<usize> = HashSet::from([0]);
    let mut values_to_explore: Vec<usize> = vec![0];

    while let Some(current_value) = values_to_explore.pop() {
        for button in &commands {
            let value_after_press =
                cap_number_by_four_digits(current_value, button.apply(current_value));

            let is_new_value = reachable_values.insert(value_after_press);

            if is_new_value {
                values_to_explore.push(value_after_press);
            }
        }
    }

    reachable_values.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn octal_fmt_test() {
        assert_eq!(octal_fmt(123), 173);
        assert_eq!(octal_fmt(173), 255);
    }

    #[test]
    fn replace_a_by_b_test() {
        assert_eq!(replace_a_by_b(101, 1, 8), 808);
        assert_eq!(replace_a_by_b(1213, 12, 5), 513);
        assert_eq!(replace_a_by_b(456, 7, 8), 456);
    }

    #[test]
    fn append_test() {
        assert_eq!(append(12, 3), 123);
        assert_eq!(append(12, 0), 120);
        assert_eq!(append(0, 5), 5);
    }

    #[test]
    fn multiply_test() {
        assert_eq!(multiply(123, 11), 1353);
        assert_eq!(multiply(0, 11), 0);
    }

    #[test]
    fn divide_test() {
        assert_eq!(divide(118, 7), 16);
        assert_eq!(divide(divide(118, 7), 7), 2);
    }

    #[test]
    fn parse_str_test() {
        assert_eq!(
            parse_str("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            vec![
                Commands::Append(9),
                Commands::Multiply(9),
                Commands::Divide(2),
                Commands::Replace(1, 9),
                Commands::Oct,
                Commands::Bksp,
            ]
        );
    }

    #[test]
    fn permutate_commands_test() {
        let a = Commands::Append(1);
        let b = Commands::Oct;
        let c = Commands::Bksp;

        assert_eq!(
            permutate_commands(vec![a, b, c], 2),
            vec![
                vec![a, b],
                vec![a, c],
                vec![b, a],
                vec![b, c],
                vec![c, a],
                vec![c, b],
            ]
        );
        assert_eq!(permutate_commands(vec![a, b, c], 3).len(), 6);
    }

    #[test]
    fn multiply_commands_list_test() {
        let a = Commands::Append(1);
        let b = Commands::Oct;

        assert_eq!(
            multiply_commands_list(vec![a, b], 3),
            vec![a, a, a, b, b, b]
        );
    }

    #[test]
    fn part1_test() {
        let ex: Vec<&str> = vec!["[9] [*9] [/2] [1->9] [oct] [bksp]"];
        assert_eq!(part1(ex), 4268);
    }

    #[test]
    fn part2_test() {
        let ex: Vec<&str> = vec!["[9] [*9] [/2] [1->9] [oct] [bksp]"];
        assert_eq!(part2(ex), 35332647);
    }
}
