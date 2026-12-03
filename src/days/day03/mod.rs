#[derive(Clone, Copy)]
pub struct Point {
    line: usize,
    column: usize,
}

impl Point {
    pub fn is_equal(&self, p: Point) -> bool {
        self.line == p.line && self.column == p.column
    }
}

pub fn is_tree(text: &str) -> bool {
    text == "#"
}

pub fn find_value(payload: Point, input: &Vec<&str>) -> Option<String> {
    input
        .get(payload.line)?
        .as_bytes()
        .get(payload.column)
        .map(|&c| (c as char).to_string())
}

fn squared_distance(a: Point, b: Point) -> usize {
    a.line.abs_diff(b.line).pow(2) + a.column.abs_diff(b.column).pow(2)
}

pub fn distances_match(p1: Point, p2: Point, p3: Point, p4: Point) -> bool {
    let mut distances = [
        squared_distance(p1, p2),
        squared_distance(p1, p3),
        squared_distance(p1, p4),
        squared_distance(p2, p3),
        squared_distance(p2, p4),
        squared_distance(p3, p4),
    ];
    distances.sort();

    let side = distances[0];
    let diagonal = distances[4];

    side > 0
        && distances[0..4].iter().all(|&d| d == side)
        && distances[4] == distances[5]
        && diagonal == 2 * side
}

pub fn part1(input: Vec<&str>) -> usize {
    let lines = input[0].len();
    let columns = input.len();
    let mut counter = 0;

    for l1 in 0..lines {
        for c1 in 0..columns {
            let tlv_value = find_value(
                Point {
                    line: l1,
                    column: c1,
                },
                &input,
            )
            .expect("Out of bounds");

            if is_tree(&tlv_value) {
                for c2 in (c1 + 1)..columns {
                    let trv_value = find_value(
                        Point {
                            line: l1,
                            column: c2,
                        },
                        &input,
                    )
                    .expect("Out of bounds");

                    if is_tree(&trv_value) {
                        let l2 = l1 + c2 - c1;

                        if l2 > lines - 1 {
                            continue;
                        }

                        let blv_value = find_value(
                            Point {
                                line: l2,
                                column: c1,
                            },
                            &input,
                        )
                        .expect("Out of bounds");

                        if is_tree(&blv_value) {
                            let brv_value = find_value(
                                Point {
                                    line: l2,
                                    column: c2,
                                },
                                &input,
                            )
                            .expect("Out of bounds");

                            if is_tree(&brv_value) {
                                counter += 1
                            }
                        }
                    }
                }
            }
        }
    }

    counter
}

pub fn shift(p: Point, dl: i64, dc: i64) -> Option<Point> {
    Some(Point {
        line: usize::try_from(p.line as i64 + dl).ok()?,
        column: usize::try_from(p.column as i64 + dc).ok()?,
    })
}

pub fn part2(input: Vec<&str>) -> usize {
    let old_squares_amount = part1(input.clone());
    println!("Old squares amount: {}", old_squares_amount);

    let lines = input[0].len();
    let columns = input.len();
    let mut counter = 0;

    for l1 in 0..lines {
        for c1 in 0..columns {
            let p1 = Point {
                line: l1,
                column: c1,
            };
            let p1_value = find_value(p1, &input).expect("Overflow");

            if !is_tree(&p1_value) {
                continue;
            }

            for c2 in 0..columns {
                for l2 in 0..lines {
                    let p2 = Point {
                        line: l2,
                        column: c2,
                    };
                    if p1.is_equal(p2) {
                        continue;
                    }
                    let p2_value = find_value(p2, &input).expect("Overflow");

                    if !is_tree(&p2_value) {
                        continue;
                    }

                    let dl = l2 as i64 - l1 as i64;
                    let dc = c2 as i64 - c1 as i64;

                    if dl == 0 || dc == 0 {
                        continue;
                    }

                    let Some(p3) = shift(p2, -dc, dl) else {
                        continue;
                    };
                    let Some(p4) = shift(p1, -dc, dl) else {
                        continue;
                    };

                    let p3_value = find_value(p3, &input).unwrap_or_default();
                    let p4_value = find_value(p4, &input).unwrap_or_default();

                    if is_tree(&p3_value) && is_tree(&p4_value) {
                        counter += 1
                    }
                }
            }
        }
    }

    let counter = counter / 4;
    println!("New squares amount: {}", counter);

    counter + old_squares_amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_test() {
        let ex1 = vec!["#...#", ".....", ".....", ".....", "#...#"];
        println!("----------------");
        println!("Exemplo 1");
        assert_eq!(part1(ex1), 1);
        println!("✔️ check");

        let ex2 = vec![".#..#", ".....", ".....", ".#..#", "....."];
        println!("----------------");
        println!("Exemplo 2");
        assert_eq!(part1(ex2), 1);
        println!("✔️ check");

        let ex3 = vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
        println!("----------------");
        println!("Exemplo 3");
        assert_eq!(part1(ex3), 1);
        println!("✔️ check");

        let ex4 = vec!["#..#", ".##.", ".##.", "#..#"];
        println!("----------------");
        println!("Exemplo 4");
        assert_eq!(part1(ex4), 2);
        println!("✔️ check");

        let ex5 = vec!["#.#.#", ".....", "#.#.#", ".....", "#.#.#"];
        println!("----------------");
        println!("Exemplo 5");
        assert_eq!(part1(ex5), 5);

        let ex6 = vec!["#####", "#####", "#####", "#####", "#####"];
        println!("----------------");
        println!("Exemplo 6");
        assert_eq!(part1(ex6), 30);
        println!("✔️ check");
    }

    #[test]
    fn part2_test() {
        let ex1 = vec![".#...", "....#", ".....", "#....", "...#."];
        println!("----------------");
        println!("Exemplo 1");
        assert_eq!(part2(ex1), 1);
        println!("✔️ check");

        let ex2 = vec![
            "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
        ];
        println!("----------------");
        println!("Exemplo 2");
        assert_eq!(part2(ex2), 6);
        println!("✔️ check");

        let ex3 = vec!["#.###", ".##.#", "##.##", ".#.#.", ".##.#"];
        println!("----------------");
        println!("Exemplo 3");
        assert_eq!(part2(ex3), 5);

        let ex4 = vec![
            "#######", "#######", "#######", "#######", "#######", "#######", "#######",
        ];
        println!("----------------");
        println!("Exemplo 4");
        assert_eq!(part2(ex4), 196);
        println!("✔️ check");
    }
}
