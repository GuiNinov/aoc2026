use std::collections::HashMap;

pub fn part1(input: Vec<&str>) -> u32 {
    let options = input.iter();
    let mut map: HashMap<&str, usize> = HashMap::new();

    for option in options {
        match map.get(option) {
            Some(&number) => map.insert(option, &number + 1),
            _ => map.insert(option, 1),
        };
    }

    let mut count_vec: Vec<_> = map.iter().collect();
    count_vec.sort_by_key(|k| k.1);

    let res: u32 = count_vec
        .iter()
        .rev()
        .take(3)
        .map(|x| x.0.parse::<u32>().unwrap())
        .product();

    res
}

pub fn part2(input: Vec<&str>) -> u32 {
    let options = input.iter();
    let mut map: HashMap<&str, usize> = HashMap::new();

    for option in options {
        match map.get(option) {
            Some(&number) => map.insert(option, &number + 1),
            _ => map.insert(option, 1),
        };
    }

    let mut count_vec: Vec<_> = map.iter().collect();
    count_vec.sort_by_key(|k| k.1);

    let res: u32 = count_vec
        .iter()
        .take(3)
        .map(|x| x.0.parse::<u32>().unwrap())
        .product();

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        let ex = vec![
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];
        assert_eq!(part1(ex), 186276);
    }

    #[test]
    fn example_part2() {
        let ex = vec![
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];
        assert_eq!(part2(ex), 193050);
    }
}
