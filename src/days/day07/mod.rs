use std::collections::HashMap;

use nalgebra::DMatrix;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coordinates {
    x: isize,
    y: isize,
}

impl Coordinates {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn from_coordinate(distance: Coordinates, point: Coordinates) -> Self {
        Self::new(point.x + distance.x, point.y + distance.y)
    }

    /// The midpoint between `p1` and `p2`.
    pub fn from_between(p1: Coordinates, p2: Coordinates) -> Self {
        Self::new((p1.x + p2.x) / 2, (p1.y + p2.y) / 2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation<'a> {
    At(Coordinates),
    From(Coordinates, &'a str),
    Between(&'a str, &'a str),
}

impl Operation<'_> {
    pub fn map_dependencies(operation: Operation) -> Vec<String> {
        match operation {
            Operation::At(_) => vec![],
            Operation::From(_, name) => vec![name.to_string()],
            Operation::Between(a, b) => vec![a.to_string(), b.to_string()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Equation {
    terms: Vec<(String, isize)>,
    constant: Coordinates,
}

impl Equation {
    pub fn from_line(line: &str) -> Self {
        let (name, operation) = parse_line(line);

        match operation {
            Operation::At(point) => Self {
                terms: vec![(name.to_string(), 1)],
                constant: point,
            },
            Operation::From(distance, origin) => Self {
                terms: vec![(name.to_string(), 1), (origin.to_string(), -1)],
                constant: distance,
            },
            Operation::Between(a, b) => Self {
                terms: vec![
                    (name.to_string(), 2),
                    (a.to_string(), -1),
                    (b.to_string(), -1),
                ],
                constant: Coordinates::new(0, 0),
            },
        }
    }

    pub fn from_position(letter: &str, position: Coordinates) -> Self {
        Self {
            terms: vec![(letter.to_string(), 1)],
            constant: position,
        }
    }
}

impl std::fmt::Display for Equation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        for (i, (letter, coefficient)) in self.terms.iter().enumerate() {
            let sign = if *coefficient < 0 { "-" } else { "+" };
            let size = coefficient.abs();

            if i == 0 {
                if *coefficient < 0 {
                    write!(f, "-")?;
                }
            } else {
                write!(f, " {sign} ")?;
            }

            if size != 1 {
                write!(f, "{size}")?;
            }
            write!(f, "{letter}")?;
        }

        write!(f, " = ({}, {})", self.constant.x, self.constant.y)
    }
}

// Roubei
fn solve_for(equations: &Vec<Equation>, letters: &Vec<String>, target: &str) -> Coordinates {
    let mut columns: HashMap<&str, usize> = HashMap::new();
    for (column, letter) in letters.iter().enumerate() {
        columns.insert(letter.as_str(), column);
    }

    let mut a = DMatrix::<f64>::zeros(equations.len(), letters.len());
    let mut b = DMatrix::<f64>::zeros(equations.len(), 2);

    for (row, equation) in equations.iter().enumerate() {
        for (letter, coefficient) in &equation.terms {
            a[(row, columns[letter.as_str()])] += *coefficient as f64;
        }
        b[(row, 0)] = equation.constant.x as f64;
        b[(row, 1)] = equation.constant.y as f64;
    }

    let solution = a
        .svd(true, true)
        .solve(&b, 1e-9)
        .expect("could not solve the system");

    let column = columns[target];
    Coordinates::new(
        solution[(column, 0)].round() as isize,
        solution[(column, 1)].round() as isize,
    )
}

fn parse_coordinates(text: &str) -> Coordinates {
    let (x, y) = text.split_once(',').expect("not a coordinate pair: {text}");
    let x = x.parse().expect("not a number: {x}");
    let y = y.parse().expect("not a number: {y}");
    Coordinates::new(x, y)
}

pub fn parse_line(line: &str) -> (&str, Operation<'_>) {
    let (name, rest) = line.split_once(" is ").expect("line without 'is': {line}");

    if let Some(point) = rest.strip_prefix("at ") {
        return (name, Operation::At(parse_coordinates(point)));
    }

    if let Some(names) = rest.strip_prefix("between ") {
        let (a, b) = names
            .split_once(" and ")
            .expect("between without 'and': {line}");
        return (name, Operation::Between(a, b));
    }

    if let Some((offset, origin)) = rest.split_once(" from ") {
        return (name, Operation::From(parse_coordinates(offset), origin));
    }

    panic!("unmapped operation: {line}")
}

pub fn find_defined_line(input: &Vec<&str>, letter: &str) -> Option<String> {
    input
        .into_iter()
        .find(|line| {
            line.split_once(" is ")
                .is_some_and(|(name, _)| name == letter)
        })
        .map(|line| line.to_string())
}

pub fn find_mentions(input: &Vec<&str>, letter: &str) -> Vec<String> {
    input
        .into_iter()
        .filter(|line| {
            let (name, operation) = parse_line(line);
            name == letter
                || Operation::map_dependencies(operation)
                    .iter()
                    .any(|dep| dep == letter)
        })
        .map(|line| line.to_string())
        .collect()
}

fn locate(operation: Operation, positions: &HashMap<String, Coordinates>) -> Option<Coordinates> {
    match operation {
        Operation::At(point) => Some(point),
        Operation::From(distance, origin) => {
            let origin = positions.get(origin)?;
            Some(Coordinates::from_coordinate(distance, *origin))
        }
        Operation::Between(a, b) => {
            let a = positions.get(a)?;
            let b = positions.get(b)?;
            Some(Coordinates::from_between(*a, *b))
        }
    }
}

pub fn part1(input: Vec<&str>) -> String {
    let shovel_line = find_defined_line(&input, "SHOVEL").expect("no line defines SHOVEL");

    let mut have_all_dependencies_mapped = false;
    let (_, shovel_operation) = parse_line(&shovel_line);
    let shovel_dependencies = Operation::map_dependencies(shovel_operation);

    let mut deps: HashMap<String, bool> = HashMap::new();
    shovel_dependencies.iter().for_each(|f| {
        deps.entry(f.clone()).or_insert(false);
    });

    while !have_all_dependencies_mapped {
        let unmapped_deps: Vec<String> = deps
            .iter()
            .filter(|(_, mapped)| !**mapped)
            .map(|(dep, _)| dep.clone())
            .collect();

        for dep in unmapped_deps {
            if let Some(dep_line) = find_defined_line(&input, &dep) {
                let (_, dep_operation) = parse_line(&dep_line);

                Operation::map_dependencies(dep_operation)
                    .into_iter()
                    .for_each(|f| {
                        deps.entry(f).or_insert(false);
                    });
            }

            deps.insert(dep, true);
        }

        have_all_dependencies_mapped = deps.values().all(|d| *d);
    }

    let mut have_all_dependencies_resolved = false;
    let mut positions: HashMap<String, Coordinates> = HashMap::new();

    while !have_all_dependencies_resolved {
        let unresolved_deps: Vec<String> = deps
            .keys()
            .filter(|dep| !positions.contains_key(*dep))
            .cloned()
            .collect();

        for dep in unresolved_deps {
            let Some(dep_line) = find_defined_line(&input, &dep) else {
                continue;
            };
            let (_, dep_operation) = parse_line(&dep_line);

            if let Some(position) = locate(dep_operation, &positions) {
                positions.insert(dep, position);
            }
        }

        have_all_dependencies_resolved = positions.len() == deps.len();
    }

    let shovel = locate(shovel_operation, &positions).expect("SHOVEL could not be located");

    format!("{},{}", shovel.x, shovel.y)
}

fn infer_from(
    letter: &str,
    mention: &str,
    positions: &HashMap<String, Coordinates>,
) -> Option<Coordinates> {
    let (name, operation) = parse_line(mention);

    let Operation::From(distance, origin) = operation else {
        return None;
    };

    if name == letter {
        let origin = positions.get(origin)?;
        return Some(Coordinates::from_coordinate(distance, *origin));
    }

    if origin == letter {
        let other = positions.get(name)?;
        return Some(Coordinates::new(other.x - distance.x, other.y - distance.y));
    }

    None
}

fn infer_between(
    letter: &str,
    mention: &str,
    positions: &HashMap<String, Coordinates>,
) -> Option<Coordinates> {
    let (name, operation) = parse_line(mention);

    let Operation::Between(a, b) = operation else {
        return None;
    };

    if name == letter {
        let a = positions.get(a)?;
        let b = positions.get(b)?;
        return Some(Coordinates::from_between(*a, *b));
    }

    let other = if a == letter {
        b
    } else if b == letter {
        a
    } else {
        return None;
    };

    let middle = positions.get(name)?;
    let other = positions.get(other)?;
    Some(Coordinates::new(
        2 * middle.x - other.x,
        2 * middle.y - other.y,
    ))
}

fn parse_unique_letters(input: &Vec<&str>) -> Vec<String> {
    let mut letters: Vec<String> = Vec::new();

    for line in input {
        let (name, operation) = parse_line(line);

        let mut mentioned = vec![name.to_string()];
        mentioned.extend(Operation::map_dependencies(operation));

        for letter in mentioned {
            if !letters.contains(&letter) {
                letters.push(letter);
            }
        }
    }

    letters
}

fn parse_undefined_letters(letters: &Vec<String>, known: &Vec<String>) -> Vec<String> {
    letters
        .iter()
        .filter(|letter| !known.contains(letter))
        .cloned()
        .collect()
}

pub fn part2(input: Vec<&str>) -> String {
    let unique_letters = parse_unique_letters(&input);

    let mut positions: HashMap<String, Coordinates> = HashMap::new();

    let mut found_new_position = true;

    while found_new_position {
        found_new_position = false;

        for letter in &unique_letters {
            if positions.contains_key(letter) {
                continue;
            }

            if let Some(defined_line) = find_defined_line(&input, letter) {
                let (_, operation) = parse_line(&defined_line);

                if let Some(position) = locate(operation, &positions) {
                    positions.insert(letter.clone(), position);
                    found_new_position = true;
                }
            }
        }
    }

    let undefined_letters =
        parse_undefined_letters(&unique_letters, &positions.keys().cloned().collect());

    let mut undefined_letters_mentions: HashMap<String, Vec<String>> = HashMap::new();

    for letter in &undefined_letters {
        let mentions = find_mentions(&input, letter);
        undefined_letters_mentions.insert(letter.clone(), mentions);
    }

    for (letter, mentions) in &undefined_letters_mentions {
        println!("{letter}:");
        for mention in mentions {
            println!("  {mention}");
        }
    }

    let mut inferred_new_position = true;

    while inferred_new_position {
        inferred_new_position = false;

        for (letter, mentions) in &undefined_letters_mentions {
            if positions.contains_key(letter) {
                continue;
            }

            for mention in mentions {
                if let Some(position) = infer_from(letter, mention, &positions)
                    .or_else(|| infer_between(letter, mention, &positions))
                {
                    positions.insert(letter.clone(), position);
                    inferred_new_position = true;
                    break;
                }
            }
        }
    }

    let remaining_undefined_letters =
        parse_undefined_letters(&unique_letters, &positions.keys().cloned().collect());

    println!("remaining undefined: {}", remaining_undefined_letters.len());

    for letter in &remaining_undefined_letters {
        println!("{letter}:");
        for mention in &undefined_letters_mentions[letter] {
            println!("  {mention}");
        }
    }

    let mut equations: Vec<Equation> = Vec::new();

    for (letter, position) in &positions {
        equations.push(Equation::from_position(letter, *position));
    }

    for line in &input {
        equations.push(Equation::from_line(line));
    }

    for equation in &equations {
        println!("  {equation}");
    }

    let x = solve_for(&equations, &unique_letters, "X");

    format!("{},{}", x.x, x.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [&str; 8] = [
        "A is at 10606,13707",
        "B is +17,-161 from A",
        "C is -91,+60 from D",
        "E is at 10379,13888",
        "G is +0,-0 from H",
        "SHOVEL is between F and C",
        "F is at 9960,13817",
        "D is between E and B",
    ];

    #[test]
    fn coordinates_test() {
        let p1 = Coordinates::new(2, 7);
        let p2 = Coordinates::new(5, 3);

        let middle = Coordinates::from_between(p1, p2);
        assert_eq!(middle, Coordinates::new(3, 5));
        assert_eq!(Coordinates::from_between(p2, p1), middle);

        assert_eq!(
            Coordinates::from_coordinate(Coordinates::new(-3, 4), p1),
            Coordinates::new(-1, 11)
        );
    }

    #[test]
    fn parse_line_test() {
        assert_eq!(
            parse_line(EXAMPLE[0]),
            ("A", Operation::At(Coordinates::new(10606, 13707)))
        );
        assert_eq!(
            parse_line(EXAMPLE[1]),
            ("B", Operation::From(Coordinates::new(17, -161), "A"))
        );
        assert_eq!(
            parse_line(EXAMPLE[4]),
            ("G", Operation::From(Coordinates::new(0, 0), "H"))
        );
        assert_eq!(
            parse_line(EXAMPLE[5]),
            ("SHOVEL", Operation::Between("F", "C"))
        );
    }

    #[test]
    fn find_line_test() {
        assert_eq!(
            find_defined_line(&EXAMPLE.to_vec(), "D"),
            Some("D is between E and B".to_string())
        );
        assert_eq!(
            find_defined_line(&EXAMPLE.to_vec(), "SHOVEL"),
            Some("SHOVEL is between F and C".to_string())
        );
        assert_eq!(find_defined_line(&EXAMPLE.to_vec(), "H"), None);
    }

    #[test]
    fn equation_test() {
        let at = Equation::from_line(EXAMPLE[0]);
        assert_eq!(at.to_string(), "A = (10606, 13707)");

        let from = Equation::from_line(EXAMPLE[1]);
        assert_eq!(from.to_string(), "B - A = (17, -161)");

        let between = Equation::from_line(EXAMPLE[7]);
        assert_eq!(between.to_string(), "2D - E - B = (0, 0)");

        let known = Equation::from_position("D", Coordinates::new(10501, 13717));
        assert_eq!(known.to_string(), "D = (10501, 13717)");
    }

    #[test]
    fn infer_from_test() {
        let mut positions: HashMap<String, Coordinates> = HashMap::new();

        positions.insert("A".to_string(), Coordinates::new(10606, 13707));
        assert_eq!(
            infer_from("B", EXAMPLE[1], &positions),
            Some(Coordinates::new(10623, 13546))
        );

        positions.clear();
        positions.insert("B".to_string(), Coordinates::new(10623, 13546));
        assert_eq!(
            infer_from("A", EXAMPLE[1], &positions),
            Some(Coordinates::new(10606, 13707))
        );

        assert_eq!(infer_from("H", EXAMPLE[4], &positions), None);
        assert_eq!(infer_from("F", EXAMPLE[5], &positions), None);
    }

    #[test]
    fn infer_between_test() {
        // D is between E and B
        let mut positions: HashMap<String, Coordinates> = HashMap::new();

        positions.insert("E".to_string(), Coordinates::new(10379, 13888));
        positions.insert("B".to_string(), Coordinates::new(10623, 13546));
        assert_eq!(
            infer_between("D", EXAMPLE[7], &positions),
            Some(Coordinates::new(10501, 13717))
        );

        positions.clear();
        positions.insert("D".to_string(), Coordinates::new(10501, 13717));
        positions.insert("E".to_string(), Coordinates::new(10379, 13888));
        assert_eq!(
            infer_between("B", EXAMPLE[7], &positions),
            Some(Coordinates::new(10623, 13546))
        );

        positions.remove("E");
        positions.insert("B".to_string(), Coordinates::new(10623, 13546));
        assert_eq!(
            infer_between("E", EXAMPLE[7], &positions),
            Some(Coordinates::new(10379, 13888))
        );

        assert_eq!(infer_between("A", EXAMPLE[7], &positions), None);
        assert_eq!(infer_between("B", EXAMPLE[1], &positions), None);
    }

    #[test]
    fn parse_unique_letters_test() {
        assert_eq!(
            parse_unique_letters(&EXAMPLE.to_vec()),
            vec!["A", "B", "C", "D", "E", "G", "H", "SHOVEL", "F"]
        );
    }

    #[test]
    fn parse_undefined_letters_test() {
        let letters: Vec<String> = vec!["A", "B", "G", "H"]
            .into_iter()
            .map(String::from)
            .collect();
        let known: Vec<String> = vec!["A", "B"].into_iter().map(String::from).collect();

        assert_eq!(parse_undefined_letters(&letters, &known), vec!["G", "H"]);
        assert_eq!(
            parse_undefined_letters(&letters, &letters),
            Vec::<String>::new()
        );
    }

    #[test]
    fn find_mentions_test() {
        assert_eq!(
            find_mentions(&EXAMPLE.to_vec(), "E"),
            vec!["E is at 10379,13888", "D is between E and B"]
        );
        assert_eq!(
            find_mentions(&EXAMPLE.to_vec(), "A"),
            vec!["A is at 10606,13707", "B is +17,-161 from A"]
        );
        assert_eq!(
            find_mentions(&EXAMPLE.to_vec(), "SHOVEL"),
            vec!["SHOVEL is between F and C"]
        );
    }

    #[test]
    fn map_dependencies_test() {
        let (_, at) = parse_line(EXAMPLE[0]);
        assert_eq!(Operation::map_dependencies(at), Vec::<String>::new());

        let (_, from) = parse_line(EXAMPLE[1]);
        assert_eq!(Operation::map_dependencies(from), vec!["A"]);

        let (_, between) = parse_line(EXAMPLE[5]);
        assert_eq!(Operation::map_dependencies(between), vec!["F", "C"]);
    }

    #[test]
    fn part1_test() {
        assert_eq!(part1(EXAMPLE.to_vec()), "10185,13797");
    }
}
