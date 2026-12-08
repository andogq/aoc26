use std::collections::BTreeMap;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Instruction<'s> {
    At(usize, usize),
    Offset(&'s str, isize, isize),
    Between(&'s str, &'s str),
}

pub fn part1(input: &str) -> usize {
    let mut instructions: Vec<_> = input
        .trim()
        .lines()
        .map(|line| {
            let mut toks = line.split_whitespace();

            let identifier = toks.next().unwrap();
            assert_eq!(toks.next().unwrap(), "is");

            (
                identifier,
                match toks.next().unwrap() {
                    "at" => {
                        let (x, y) = toks.next().unwrap().split_once(',').unwrap();
                        Instruction::At(x.parse().unwrap(), y.parse().unwrap())
                    }
                    "between" => {
                        let a = toks.next().unwrap();
                        assert_eq!(toks.next().unwrap(), "and");
                        let b = toks.next().unwrap();
                        Instruction::Between(a, b)
                    }
                    point => {
                        let (x, y) = point.split_once(',').unwrap();
                        assert_eq!(toks.next().unwrap(), "from");
                        let origin = toks.next().unwrap();
                        Instruction::Offset(origin, x.parse().unwrap(), y.parse().unwrap())
                    }
                },
            )
        })
        .collect();

    let mut locations = BTreeMap::<&str, (usize, usize)>::new();

    loop {
        let mut solved = 0;
        let mut retry = Vec::new();

        while let Some((identifier, instruction)) = instructions.pop() {
            let (x, y) = match instruction {
                Instruction::At(x, y) => (x, y),
                Instruction::Offset(point, dx, dy) => {
                    let Some((px, py)) = locations.get(point).cloned() else {
                        retry.push((identifier, instruction));
                        continue;
                    };
                    (
                        px.checked_add_signed(dx).unwrap(),
                        py.checked_add_signed(dy).unwrap(),
                    )
                }
                Instruction::Between(a, b) => {
                    let (Some((ax, ay)), Some((bx, by))) =
                        (locations.get(a).cloned(), locations.get(b).cloned())
                    else {
                        retry.push((identifier, instruction));
                        continue;
                    };
                    (
                        ax.checked_add_signed(bx.checked_signed_diff(ax).unwrap() / 2)
                            .unwrap(),
                        ay.checked_add_signed(by.checked_signed_diff(ay).unwrap() / 2)
                            .unwrap(),
                    )
                }
            };

            assert!(locations.insert(identifier, (x, y)).is_none());
            solved += 1;
        }

        if solved == 0 {
            break;
        }
        std::mem::swap(&mut instructions, &mut retry);
    }

    let (x, y) = locations.get("SHOVEL").unwrap();
    x * 10usize.pow(5) + y
}

pub fn part2(input: &str) -> usize {
    let compressed_rows: Vec<_> = input
        .trim()
        .lines()
        .map(|line| {
            let mut toks = line.split_whitespace();

            let identifier = toks.next().unwrap();
            assert_eq!(toks.next().unwrap(), "is");

            (
                identifier,
                match toks.next().unwrap() {
                    "at" => {
                        let (x, y) = toks.next().unwrap().split_once(',').unwrap();
                        Instruction::At(x.parse().unwrap(), y.parse().unwrap())
                    }
                    "between" => {
                        let a = toks.next().unwrap();
                        assert_eq!(toks.next().unwrap(), "and");
                        let b = toks.next().unwrap();
                        Instruction::Between(a, b)
                    }
                    point => {
                        let (x, y) = point.split_once(',').unwrap();
                        assert_eq!(toks.next().unwrap(), "from");
                        let origin = toks.next().unwrap();
                        Instruction::Offset(origin, x.parse().unwrap(), y.parse().unwrap())
                    }
                },
            )
        })
        .map(|(point, instruction)| match instruction {
            Instruction::At(x, y) => (vec![(point, 1.0)], (x as f32, y as f32)),
            Instruction::Offset(to, x, y) => (vec![(point, 1.0), (to, -1.0)], (x as f32, y as f32)),
            Instruction::Between(a, b) => (vec![(point, 2.0), (a, -1.0), (b, -1.0)], (0.0, 0.0)),
        })
        .collect();

    let index_lookup = compressed_rows
        .iter()
        .flat_map(|(terms, _)| terms)
        .map(|(term, _)| *term)
        .fold(BTreeMap::new(), |mut ids, term| {
            let next_id = ids.len();
            ids.entry(term).or_insert(next_id);
            ids
        });

    let size = index_lookup.len();
    let matrix: Vec<_> = compressed_rows
        .into_iter()
        .map(|(terms, (x, y))| {
            let mut row = vec![0.0; size + 2];

            for (point, factor) in terms {
                row[index_lookup[point]] += factor;
            }

            row[size] = x;
            row[size + 1] = y;

            row
        })
        .collect();

    let matrix = {
        let mut matrix = matrix;

        let mut p_row = 0;
        let mut p_col = 0;

        while p_row < matrix.len() && p_col < matrix[p_row].len() - 2 {
            let max_row = (p_row..matrix.len())
                .max_by(|row_a, row_b| {
                    let a = matrix[*row_a][p_col].abs();
                    let b = matrix[*row_b][p_col].abs();
                    a.total_cmp(&b)
                })
                .unwrap();

            if matrix[max_row][p_col] == 0.0 {
                p_col += 1;
                continue;
            }

            matrix.swap(p_row, max_row);

            for row in 0..matrix.len() {
                if row == p_row {
                    continue;
                }

                let f = matrix[row][p_col] / matrix[p_row][p_col];
                for col in 0..matrix[row].len() {
                    matrix[row][col] -= matrix[p_row][col] * f;
                }
            }

            let pivot_value = matrix[p_row][p_col];
            for col in 0..matrix[p_row].len() {
                matrix[p_row][col] /= pivot_value;
            }

            p_row += 1;
            p_col += 1;
        }

        matrix
    };

    let x_index = index_lookup["X"];
    let x_row = matrix.iter().find(|row| row[x_index] == 1.0).unwrap();

    let mut values = x_row
        .iter()
        .skip(x_row.len() - 2)
        .map(|n| n.round() as usize);
    let x = values.next().unwrap();
    let y = values.next().unwrap();
    x * 10usize.pow(5) + y
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SAMPLE_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[rstest]
    #[case(SAMPLE_INPUT, 10185_13797)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(SAMPLE_INPUT, 0)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
