pub fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|barcode| {
            let max = barcode.chars().count();
            'instruction_count: for instruction_count in 1..max {
                let mut instructions = vec![None; instruction_count];

                for (i, char) in barcode.chars().enumerate() {
                    if char == '?' {
                        // This char doesn't matter, try the next one.
                        continue;
                    }

                    let instruction_i = i % instruction_count;
                    if *instructions[instruction_i].get_or_insert(char) != char {
                        // Char must match it's position in the barcode.
                        continue 'instruction_count;
                    }
                }

                return instruction_count;
            }

            max
        })
        .sum()
}

pub fn part2(input: &str) -> usize {
    let barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let max = barcode.chars().count();
    'instruction_count: for instruction_count in 1..max {
        let mut instructions = vec![None; instruction_count];

        for (i, char) in barcode.chars().enumerate() {
            if char == '?' {
                // This char doesn't matter, try the next one.
                continue;
            }

            let instruction_i = i % instruction_count;
            if *instructions[instruction_i].get_or_insert(char) != char {
                // Char must match it's position in the barcode.
                continue 'instruction_count;
            }
        }

        return instruction_count;
    }

    max
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SAMPLE_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case(SAMPLE_INPUT, 16)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    const PART2_SAMPLE: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[rstest]
    #[case(PART2_SAMPLE, 16)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
