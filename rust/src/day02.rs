const WAYPOINTS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];
fn waypoint_to_id(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        c => panic!("Unknown char: {c}"),
    }
}

fn distance_to(target: usize, index: usize) -> usize {
    target + if target <= index { WAYPOINTS.len() } else { 0 } - index
}

pub fn part1(input: &str) -> usize {
    let mut distance = 0;
    let mut index = 0;
    for i in input.trim().chars().map(waypoint_to_id) {
        distance += distance_to(i, index);
        index = i;
    }

    distance
}

pub fn part2(input: &str) -> usize {
    let mut instructions =
        input
            .trim()
            .chars()
            .map(waypoint_to_id)
            .fold([0; 6], |mut instructions, instruction| {
                instructions[instruction] += 1;
                instructions
            });

    let mut distance = 0;
    let mut index = 0;

    while let Some((instruction, travelled)) = instructions
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(i, _)| (i, distance_to(i, index)))
        .max_by_key(|(_, distance)| *distance)
    {
        distance += travelled;

        instructions[instruction] -= 1;
        index = instruction;
    }

    distance
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
