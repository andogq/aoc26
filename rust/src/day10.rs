use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Default)]
struct Map {
    paths: BTreeSet<(usize, usize)>,
    robots: BTreeSet<(usize, usize)>,
    shelters: BTreeSet<(usize, usize)>,
}

pub fn part1(input: &str) -> usize {
    let maps = input
        .split("\n\n")
        .map(|map| {
            map.lines()
                .enumerate()
                .flat_map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .map(move |(x, char)| ((x, y), char))
                        .filter(|(_, char)| *char != '#')
                })
                .fold(Map::default(), |mut map, (pos, char)| {
                    map.paths.insert(pos);
                    match char {
                        '@' => {
                            map.robots.insert(pos);
                        }
                        'S' => {
                            map.shelters.insert(pos);
                        }
                        _ => {}
                    }

                    map
                })
        })
        .collect::<Vec<_>>();

    maps.into_iter()
        .map(|map| {
            let Map {
                paths,
                robots,
                shelters,
            } = map;
            let mut robot_distances = Vec::new();
            for &robot in &robots {
                let mut min_distances = BTreeMap::new();

                let mut search = VecDeque::from_iter([(robot, 0usize)]);
                let mut visited = BTreeSet::new();
                while let Some((pos, distance)) = search.pop_front() {
                    if visited.contains(&pos) {
                        continue;
                    }
                    visited.insert(pos);

                    if shelters.contains(&pos) && !min_distances.contains_key(&pos) {
                        min_distances.insert(pos, distance);

                        // If all shelters have been found, no need to continue searching.
                        if min_distances.len() == shelters.len() {
                            break;
                        }
                    }

                    let (x, y) = pos;
                    search.extend(
                        [(-1, 0), (1, 0), (0, -1), (0, 1)]
                            .into_iter()
                            .flat_map(|(dx, dy)| {
                                Some((x.checked_add_signed(dx)?, y.checked_add_signed(dy)?))
                            })
                            .filter(|pos| paths.contains(pos) && !visited.contains(pos))
                            .map(|pos| (pos, distance + 1)),
                    )
                }
                robot_distances.push(min_distances);
            }

            // Give shelters a stable ID.
            let robot_distances = robot_distances
                .into_iter()
                .map(Vec::from_iter)
                .collect::<Vec<_>>();

            let viable_options = robot_distances
                .iter()
                .map(|robot_shelters| robot_shelters.len())
                .product();
            (0..viable_options)
                .scan(
                    (vec![0; robots.len()], 0),
                    |(indexes, next_increment), _| {
                        let output = robot_distances
                            .iter()
                            .zip(&*indexes)
                            // TODO: Maybe need to ensure that on this permutation, robots aren't
                            // occupying the same shelter.
                            .map(|(distances, i)| distances[*i].1)
                            .sum::<usize>();

                        indexes[*next_increment] += 1;
                        if indexes[*next_increment] >= robot_distances[*next_increment].len() {
                            indexes[*next_increment] = 0;
                            *next_increment += 1;
                        }
                        if *next_increment >= indexes.len() {
                            *next_increment = 0;
                        }

                        Some(output)
                    },
                )
                .min()
                .unwrap()
        })
        .product()
}

pub fn part2(input: &str) -> usize {
    let maps = input
        .split("\n\n")
        .map(|map| {
            map.lines()
                .enumerate()
                .flat_map(|(y, line)| {
                    line.chars()
                        .enumerate()
                        .map(move |(x, char)| ((x, y), char))
                        .filter(|(_, char)| *char != '#')
                })
                .fold(Map::default(), |mut map, (pos, char)| {
                    map.paths.insert(pos);
                    match char {
                        '@' => {
                            map.robots.insert(pos);
                        }
                        'S' => {
                            map.shelters.insert(pos);
                        }
                        _ => {}
                    }

                    map
                })
        })
        .collect::<Vec<_>>();

    maps.into_iter()
        .map(|map| {
            let Map {
                paths,
                robots,
                shelters,
            } = map;

            const MAX_ROBOTS: usize = 12;
            assert!(robots.len() <= MAX_ROBOTS);

            let robot_count = robots.len();
            let robots = {
                let mut robots = robots.into_iter();
                std::array::from_fn::<_, MAX_ROBOTS, _>(|_| robots.next().unwrap_or((0, 0)))
            };

            let mut search = VecDeque::from_iter([(robots, 0, (0, 0))]);
            let mut visited = BTreeSet::from_iter([robots]);
            while let Some((robot_locations, distance, last_instruction)) = search.pop_front() {
                let distance = distance + 1;

                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    // Calculate the next locations.
                    let robot_locations = robot_locations.map(|(x, y)| {
                        if x == 0 && y == 0 {
                            return (0, 0);
                        }

                        let new_pos = (x.strict_add_signed(dx), y.strict_add_signed(dy));
                        if paths.contains(&new_pos) {
                            new_pos
                        } else {
                            (x, y)
                        }
                    });

                    // Mark them as visited.
                    if !visited.insert(robot_locations) {
                        continue;
                    }

                    // Check if it's the goal.
                    if robot_locations
                        .iter()
                        .take(robot_count)
                        .all(|pos| shelters.contains(pos))
                    {
                        return distance;
                    }

                    search.push_back((robot_locations, distance, (dx, dy)));
                }
            }

            unreachable!()
        })
        .product()
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SMALL_INPUT: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const MEDIUM_INPUT: &str = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const LARGE_INPUT: &str = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    fn sample_input() -> String {
        format!("{SMALL_INPUT}\n\n{MEDIUM_INPUT}\n\n{LARGE_INPUT}")
    }

    #[rstest]
    #[case(SMALL_INPUT, 28)]
    #[case(MEDIUM_INPUT, 36)]
    #[case(LARGE_INPUT, 48)]
    #[case(&sample_input(), 48384)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(SMALL_INPUT, 21)]
    #[case(MEDIUM_INPUT, 16)]
    #[case(LARGE_INPUT, 34)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
