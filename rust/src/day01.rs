use std::collections::BTreeMap;

pub fn part1(input: &str) -> usize {
    let mut ids = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .fold(BTreeMap::new(), |mut map, id| {
            *map.entry(id).or_insert(0) += 1;
            map
        })
        .into_iter()
        .collect::<Vec<_>>();
    ids.sort_unstable_by_key(|(_, count)| *count);
    ids.into_iter().rev().take(3).map(|(num, _)| num).product()
}

pub fn part2(input: &str) -> usize {
    let mut ids = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .fold(BTreeMap::new(), |mut map, id| {
            *map.entry(id).or_insert(0) += 1;
            map
        })
        .into_iter()
        .collect::<Vec<_>>();
    ids.sort_unstable_by_key(|(_, count)| *count);
    ids.into_iter().take(3).map(|(num, _)| num).product()
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SAMPLE_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[rstest]
    #[case(SAMPLE_INPUT, 186276)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(SAMPLE_INPUT, 193050)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
