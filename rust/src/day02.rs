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
    const SAMPLE_INPUT: &str = crate::puzzle_sample!(day02);

    #[test]
    fn part1() {
        let answer = super::part1(SAMPLE_INPUT);
        assert_eq!(answer, 11);
    }

    #[test]
    fn part2() {
        let answer = super::part2(SAMPLE_INPUT);
        assert_eq!(answer, 103);
    }
}
