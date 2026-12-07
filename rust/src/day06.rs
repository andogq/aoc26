// 47,59
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub fn part1(input: &str) -> usize {
    let mut connections: BTreeMap<usize, BTreeSet<usize>> = input
        .lines()
        .map(|line| line.split_once('-').unwrap())
        .map(|(id, connections)| {
            (
                id.parse().unwrap(),
                connections.split(',').map(|n| n.parse().unwrap()),
            )
        })
        .fold(BTreeMap::new(), |mut connections, (id, new_connections)| {
            for connection in new_connections {
                connections.entry(id).or_default().insert(connection);
                connections.entry(connection).or_default().insert(id);
            }

            connections
        });

    loop {
        let targets = connections
            .iter()
            .filter(|(_, connections)| connections.len() == 1 || connections.len() == 2)
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();
        if targets.is_empty() {
            break;
        }
        for target in targets {
            for outbound in connections.remove(&target).unwrap() {
                connections.get_mut(&outbound).unwrap().remove(&target);
            }
        }
    }

    assert_eq!(connections.len(), 1);
    *connections.keys().next().unwrap()
}

pub fn part2(input: &str) -> usize {
    #[cfg(not(test))]
    const ANCHORS: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
    #[cfg(test)]
    const ANCHORS: [(usize, usize); 3] = [(11, 20), (10, 22), (12, 20)];

    #[cfg(not(test))]
    const TARGET: usize = 2026;
    #[cfg(test)]
    const TARGET: usize = 7;

    // 1: (11, 20)
    // 2: (10, 22)
    // 3: (12, 20)
    // 7: (12, 22)
    //
    // 1 -> 2: 3
    // 1 -> 3: 1
    //
    // 2 -> 1: 3
    // 2 -> 3: 4
    //
    // 3 -> 1: 1
    // 3 -> 2: 4
    //
    // 1 -> 7: 3
    // 2 -> 7: 2
    // 3 -> 7: 2

    let connections: BTreeMap<usize, BTreeSet<usize>> = input
        .lines()
        .map(|line| line.split_once('-').unwrap())
        .map(|(id, connections)| {
            (
                id.parse().unwrap(),
                connections.split(',').map(|n| n.parse().unwrap()),
            )
        })
        .fold(BTreeMap::new(), |mut connections, (id, new_connections)| {
            for connection in new_connections {
                connections.entry(id).or_default().insert(connection);
                connections.entry(connection).or_default().insert(id);
            }

            connections
        });

    fn find_point(
        connections: &BTreeMap<usize, BTreeSet<usize>>,
        anchors: impl Iterator<Item = ((usize, usize), usize)>,
        target: usize,
    ) -> Vec<(usize, usize)> {
        let mut candidates = BTreeMap::<(usize, usize), usize>::new();

        for ((x, y), anchor) in anchors {
            let target_distance = {
                let mut search = VecDeque::from_iter([(anchor, 0usize)]);
                let mut visited = BTreeSet::new();
                let mut target_distance = None;
                while let Some((point, distance)) = search.pop_front() {
                    if point == target {
                        target_distance = Some(target_distance.unwrap_or(distance).min(distance));
                    }

                    if visited.contains(&point) {
                        continue;
                    }

                    visited.insert(point);

                    search.extend(
                        connections
                            .get(&point)
                            .unwrap()
                            .iter()
                            .cloned()
                            .map(|neighbour| (neighbour, distance + 1)),
                    );
                }
                target_distance.unwrap()
            };
            (0..=target_distance)
                .map(|dx| (dx as isize, (target_distance - dx) as isize))
                .flat_map(|(dx, dy)| [(dx, dy), (-dx, dy), (dx, -dy), (-dx, -dy)])
                .flat_map(|(dx, dy)| Some((x.checked_add_signed(dx)?, y.checked_add_signed(dy)?)))
                .collect::<BTreeSet<_>>()
                .into_iter()
                .for_each(|coordinate| {
                    *candidates.entry(coordinate).or_default() += 1;
                });
        }
        candidates
            .into_iter()
            .filter(|(_, matches)| *matches == ANCHORS.len())
            .map(|(coordinate, _)| coordinate)
            .collect()
    }

    let mut anchors = ANCHORS.iter().cloned().zip(1usize..).collect::<Vec<_>>();
    let mut search = connections.keys().cloned().collect::<VecDeque<_>>();
    let mut matches = vec![];
    while let Some(point) = search.pop_front() {
        let candidates = find_point(&connections, anchors.iter().cloned(), point);
        if candidates.len() == 1 {
            anchors.push((candidates[0], point));

            matches = find_point(&connections, anchors.iter().cloned(), TARGET);
            if matches.len() == 1 {
                break;
            }
        } else {
            search.push_back(point);
        }
    }
    dbg!(&anchors);

    // Find distance from each anchor to target.
    // For each anchor, calculate coordinates matching that distance.
    // Location is the overlap.
    dbg!(&matches);
    assert_eq!(matches.len(), 1);

    let (x, y) = matches[0];

    x * 100 + y
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const SAMPLE_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[rstest]
    #[case(SAMPLE_INPUT, 6)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(SAMPLE_INPUT, 1222)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
