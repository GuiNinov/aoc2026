pub fn infer_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let total_chars = chars.len();

    let mut pattern: Option<String> = None;

    for c in 1..=total_chars {
        let slice: String = chars[..c].iter().collect();

        // println!("Slice: {}", slice);

        let mut all_equal = true;

        for start in 0..c {
            let mut seen: Option<char> = None;
            for i in (start..total_chars).step_by(c) {
                if chars[i] == '?' {
                    continue;
                }
                match seen {
                    None => seen = Some(chars[i]),
                    Some(s) if s != chars[i] => all_equal = false,
                    _ => {}
                }
            }
        }

        if all_equal {
            println!("Padrão encontrado: {}", slice);
            pattern = Some(slice);
            break;
        }
    }

    let instructions: usize = match pattern {
        Some(v) => v.chars().count(),
        None => {
            println!("Nenhum padrão encontrado");
            0
        }
    };

    instructions
}

pub fn part1(input: Vec<&str>) -> usize {
    let mut total = 0;
    for i in input {
        total += infer_instructions(i);
    }
    total
}

pub fn part2(input: Vec<&str>) -> usize {
    infer_instructions(&input.join(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        let ex1: Vec<&str> = vec![];
        println!("----------------");
        println!("Exemplo 1");
        assert_eq!(part1(ex1), 0);
        println!("✔️ check");
    }

    #[test]
    fn infer_instructions_test() {
        println!("----------------");
        println!("Exemplo 1");
        assert_eq!(infer_instructions("rgbrgbrgbr"), 3);
        println!("✔️ check");

        println!("----------------");
        println!("Exemplo 2");
        assert_eq!(infer_instructions("?rv"), 2);
        println!("✔️ check");

        println!("----------------");
        println!("Exemplo 3");
        assert_eq!(infer_instructions("o??v???y"), 5);
        println!("✔️ check");

        println!("----------------");
        println!("Exemplo 4");
        assert_eq!(infer_instructions("??bg?v??"), 4);
        println!("✔️ check");

        println!("----------------");
        println!("Exemplo 5");
        assert_eq!(infer_instructions("??b?????"), 1);
        println!("✔️ check");

        println!("----------------");
        println!("Exemplo 6");
        assert_eq!(infer_instructions("????????"), 1);
        println!("✔️ check");
    }

    #[test]
    fn part2_test() {
        let ex1: Vec<&str> = vec![];
        println!("----------------");
        println!("Exemplo 1");
        assert_eq!(part2(ex1), 0);
        println!("✔️ check");
    }
}
