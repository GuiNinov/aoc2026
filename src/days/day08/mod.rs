pub fn find_next_string(prev: &str, step: usize) -> String {
    let (_, s) = prev.split_at(step - 1);
    let taken: Vec<char> = s.chars().take(step).collect();
    let next: String = taken.into_iter().rev().collect();
    prev.to_string() + &next
}

pub fn part1(input: Vec<&str>) -> String {
    let seed = input[0].strip_prefix("Seed: ").expect("Should have seed");
    let start: usize = input[1]
        .strip_prefix("Password start: ")
        .expect("Should have number")
        .parse()
        .expect("Should be a number");
    let length: usize = input[2]
        .strip_prefix("Password length: ")
        .expect("Should have seed")
        .parse()
        .expect("Should be a number");

    let mut step = 1;
    let mut text = seed.to_string();

    while text.len() < start - 1 + length {
        text = find_next_string(&text, step);
        step += 1;
    }

    text[start - 1..start - 1 + length].to_string()
}

pub fn part2(input: Vec<&str>) -> String {
    let seed = input[0].strip_prefix("Seed: ").expect("Should have seed");
    let start_i: usize = input[1]
        .strip_prefix("Password start: ")
        .expect("Should have number")
        .parse()
        .expect("Should be a number");
    let start = start_i + 100000000000000;
    let length: usize = input[2]
        .strip_prefix("Password length: ")
        .expect("Should have seed")
        .parse()
        .expect("Should be a number");

    let first_password_index = start - 1;
    let mut password = String::new();

    for offset_in_password in 0..length {
        let index_in_text = first_password_index + offset_in_password;
        password.push(char_at(seed, index_in_text));
    }

    password
}

fn text_len_after_steps(seed_len: usize, steps_done: usize) -> usize {
    seed_len + steps_done * (steps_done + 1) / 2
}

fn step_that_wrote(seed_len: usize, index_in_text: usize) -> usize {
    let chars_added_after_seed = index_in_text - seed_len;
    let mut step = ((2 * chars_added_after_seed) as f64).sqrt() as usize;
    if step < 1 {
        step = 1;
    }

    while step > 1 && text_len_after_steps(seed_len, step - 1) > index_in_text {
        step -= 1;
    }
    while text_len_after_steps(seed_len, step) <= index_in_text {
        step += 1;
    }

    step
}

pub fn char_at(seed: &str, index_in_text: usize) -> char {
    let seed_len = seed.len();
    let mut current_index = index_in_text;

    while current_index >= seed_len {
        let step = step_that_wrote(seed_len, current_index);

        let chunk_start = text_len_after_steps(seed_len, step - 1);
        let offset_in_chunk = current_index - chunk_start;

        let source_start = step - 1;
        let source_last = source_start + step - 1;
        let copied_from_index = source_last - offset_in_chunk;

        current_index = copied_from_index;
    }

    seed.as_bytes()[current_index] as char
}
// SEED + start - 1 + length =
// N = 0 | abcde | 5
// N = 1 | N0 + P0 | 5 + 1
// N = 2 | N0 + P0 + P2 + P1 | (5 + 1) + 2 = 8 | 8 - 5 => 3 increments => {
// while true {
// let x - 1
// }
// }
// N = 3 | N0 + P0 + P2 + P1 + P4 + P3 + P2 | 5 + 1 + 2 + 3
// N = 4 | N0 + P0 + P2 + P1 + P4 + P3 + P2 + P3 + P4 + P0 + P1;
// N = 5 | N0 + P0 + P2 + P1 + P4 + P3 + P2 + P3 + P4 + P0 + P1 + P4 + P3 + P2 + P1 + P0

// Nk = Somatorio[i|0->k|] pos(Ni)
#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [&str; 3] = ["Seed: abcde", "Password start: 60", "Password length: 8"];

    #[test]
    fn find_next_string_test() {
        assert_eq!(find_next_string("abcde", 1), "abcdea");
        assert_eq!(find_next_string("abcdea", 2), "abcdeacb");
        assert_eq!(find_next_string("abcde", 4), "abcdeed");
    }

    #[test]
    fn part1_test() {
        assert_eq!(part1(EXAMPLE.to_vec()), "dceacbed");
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(EXAMPLE.to_vec()), "edebcaac");
    }
}
