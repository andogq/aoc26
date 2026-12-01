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
    ids.into_iter()
        .rev()
        .take(3)
        .map(|(num, _)| dbg!(num))
        .product()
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
    ids.into_iter().take(3).map(|(num, _)| dbg!(num)).product()
}

#[cfg(test)]
mod test {
    const SAMPLE_INPUT: &str = crate::puzzle_sample!(day01);

    #[test]
    fn part1() {
        let answer = super::part1(SAMPLE_INPUT);
        assert_eq!(answer, 186276);
    }

    #[test]
    fn part2() {
        let answer = super::part2(SAMPLE_INPUT);
        assert_eq!(answer, 193050);
    }
}
