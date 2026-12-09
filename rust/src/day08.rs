use std::collections::BTreeMap;

pub fn part1(input: &str) -> usize {
    let mut lines = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1);
    let seed = lines.next().unwrap();
    let start: usize = lines.next().unwrap().parse().unwrap();
    let length: usize = lines.next().unwrap().parse().unwrap();

    let min_length = start + length;

    let mut seed = seed.to_string();
    seed.reserve(min_length - seed.len());
    let mut i = 1;
    while seed.len() < min_length {
        let next = seed.chars().skip(i - 1).take(i).collect::<Vec<_>>();
        for c in next.into_iter().rev() {
            seed.push(c);
        }

        i += 1;
    }

    let answer = &seed[start - 1..start - 1 + length];
    // assert_eq!(answer, "dceacbed");

    0
}

fn get_password_char(cache: &mut BTreeMap<usize, char>, seed: &str, start: usize) -> char {
    if let Some(c) = cache.get(&start) {
        return *c;
    }

    let answer = if let Some(c) = seed.chars().nth(start) {
        // Base case: char originates from seed.
        c
    } else {
        // Number of iterations required for a long enough seed.
        let (size, n) = (1..)
            .scan(seed.len(), |length, i| {
                *length += i;
                Some((*length, i))
            })
            .find(|(length, _)| *length > start)
            .unwrap();

        let remainder = size - start - 1;

        get_password_char(cache, seed, n - 1 + remainder)
    };
    cache.insert(start, answer);
    answer
}

pub fn part2(input: &str) -> usize {
    let mut lines = input
        .trim()
        .lines()
        .map(|line| line.split_once(": ").unwrap().1);
    let seed = lines.next().unwrap();
    let start: usize = 100000000000000 + lines.next().unwrap().parse::<usize>().unwrap() - 1;
    let length: usize = lines.next().unwrap().parse().unwrap();

    let mut cache = BTreeMap::new();

    let answer = (0..length)
        .map(|i| get_password_char(&mut cache, seed, start + i))
        .collect::<String>();

    assert_eq!(answer, "edebcaac");

    0
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SAMPLE_INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[rstest]
    #[case(SAMPLE_INPUT, 0)]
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

    #[rstest]
    #[case(0, 'a')]
    #[case(5, 'a')]
    #[case(6, 'c')]
    #[case(7, 'b')]
    #[case(10, 'c')]
    #[case(100000000000060 - 1, 'e')]
    fn char(#[case] start: usize, #[case] expected: char) {
        assert_eq!(super::get_password_char("abcde", start), expected);
    }
}
