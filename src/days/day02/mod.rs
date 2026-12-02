use std::collections::HashMap;

fn new_position(old_position: usize, old_index: usize, char_str: &str) -> usize {
    let pattern = "roygbv";
    let char = char_str.chars().next().unwrap();
    let new_index = pattern.chars().position(|c| c == char).unwrap();

    if old_index < new_index {
        old_position + new_index - old_index
    } else {
        old_position + (6 - old_index + new_index)
    }
}

fn rearrange(program: &str) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();

    for c in program.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let r = 'r';
    let v = 'v';
    let b = 'b';
    let g = 'g';
    let y = 'y';
    let o = 'o';

    let mut new_program: Vec<String> = Vec::new();

    counts.get(&r).map(|k| {
        for _ in 0..*k {
            new_program.push(r.to_string())
        }
    });

    counts.get(&v).map(|k| {
        for _ in 0..*k {
            new_program.push(v.to_string())
        }
    });
    counts.get(&b).map(|k| {
        for _ in 0..*k {
            new_program.push(b.to_string())
        }
    });
    counts.get(&g).map(|k| {
        for _ in 0..*k {
            new_program.push(g.to_string())
        }
    });
    counts.get(&y).map(|k| {
        for _ in 0..*k {
            new_program.push(y.to_string())
        }
    });
    counts.get(&o).map(|k| {
        for _ in 0..*k {
            new_program.push(o.to_string())
        }
    });

    new_program.join("")
}

pub fn part1(input: &str) -> usize {
    let pattern = "roygbv";

    let mut position = 0;
    let mut index = 0;
    let mut counter = 0;

    input.chars().for_each(|c| {
        let np = new_position(position, index, &c.to_string());
        counter += np - position;
        position = np;
        index = pattern.chars().position(|pc| pc == c).unwrap();
    });

    println!("Total {}", counter);

    counter
}

pub fn part2(input: &str) -> usize {
    let rearranged = rearrange(input);
    part1(&rearranged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_position_test() {
        assert_eq!(new_position(1, 0, "r"), 7);
        assert_eq!(new_position(0, 0, "o"), 1);
        assert_eq!(new_position(0, 0, "b"), 4);
        assert_eq!(new_position(1, 1, "b"), 4);
    }

    #[test]
    fn part1_test() {
        let instruction_2 = "vbgyor";
        let instruction_3 = "vvvvvv";
        let instruction_4 = "obbvb";

        assert_eq!(part1(instruction_2), 30);
        assert_eq!(part1(instruction_3), 35);
        assert_eq!(part1(instruction_4), 16);
    }

    #[test]
    fn rearrange_test() {
        let instruction_1 = "vrvbvg";
        let instruction_2 = "rybryb";

        assert_eq!(rearrange(instruction_1), "rvvvbg");
        assert_eq!(rearrange(instruction_2), "rrbbyy");
    }

    #[test]
    fn part2_test() {
        let instruction_2 = "vrvbvg";
        let instruction_3 = "groovyyoyo";
        let instruction_4 = "roygbvroygbvroygbv";

        assert_eq!(part2(instruction_2), 33);
        assert_eq!(part2(instruction_3), 55);
        assert_eq!(part2(instruction_4), 103);
    }
}
