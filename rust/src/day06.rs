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

    let (size, x_edge, y_edge) = {
        let mut corners = connections
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .map(|(id, _)| *id);
        let origin = corners.next().unwrap();

        let mut next_points = connections
            .get(&origin)
            .unwrap()
            .iter()
            .filter(|id| connections.get(*id).unwrap().len() == 3)
            .cloned();
        let mut x_point = next_points.next().unwrap();
        let mut y_point = next_points.next().unwrap();

        let mut x_edge = vec![(origin, 0)];
        let mut y_edge = vec![(origin, 0)];

        // Trace the edges.
        let mut distance = 1usize;
        loop {
            x_edge.push((x_point, distance));
            y_edge.push((y_point, distance));

            let x_connections = connections.get(&x_point).unwrap();
            let y_connections = connections.get(&y_point).unwrap();

            if x_connections.len() == 2 || y_connections.len() == 2 {
                assert_eq!(x_connections.len(), y_connections.len());
                break;
            }

            let x_candidate = x_connections
                .iter()
                .cloned()
                .filter(|id| !x_edge.iter().any(|(p, _)| id == p))
                .find(|id| connections.get(id).unwrap().len() < 4);
            let y_candidate = y_connections
                .iter()
                .cloned()
                .filter(|id| !y_edge.iter().any(|(p, _)| id == p))
                .find(|id| connections.get(id).unwrap().len() < 4);

            if x_candidate.is_none() && y_candidate.is_none() {
                break;
            }

            x_point = x_candidate.unwrap();
            y_point = y_candidate.unwrap();

            distance += 1;
        }

        (distance + 1, x_edge, y_edge)
    };

    let targets: BTreeMap<_, _> = vec![1, 2, 3, TARGET]
        .into_iter()
        .map(|target| {
            let [x, y] = [&x_edge, &y_edge].map(|edge| {
                edge.iter()
                    .min_by_key(|(edge_point, _)| {
                        let mut search = VecDeque::from_iter([(*edge_point, 0)]);
                        let mut visited = BTreeSet::new();
                        while let Some((point, distance)) = search.pop_front() {
                            if point == target {
                                return distance;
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
                                    .filter(|connection| !visited.contains(connection))
                                    .map(|connection| (connection, distance + 1)),
                            );
                        }
                        panic!("couldn't find point")
                    })
                    .map(|(_, distance)| distance)
                    .cloned()
                    .unwrap()
            });

            (target, (x, y))
        })
        .collect();

    // Determine the coordinate system.
    let mut coords = (1usize..)
        .zip(ANCHORS)
        .map(|(id, pos)| (pos, targets.get(&id).cloned().unwrap()));

    let a = coords.next().unwrap();
    let b = coords.next().unwrap();

    let real_v = (
        b.0.0.checked_signed_diff(a.0.0).unwrap(),
        b.0.1.checked_signed_diff(a.0.1).unwrap(),
    );
    let fake_v = (
        b.1.0.checked_signed_diff(a.1.0).unwrap(),
        b.1.1.checked_signed_diff(a.1.1).unwrap(),
    );

    let target_coords = targets.get(&TARGET).cloned().unwrap();
    let mut a_to_target = (
        target_coords.0.checked_signed_diff(a.1.0).unwrap(),
        target_coords.1.checked_signed_diff(a.1.1).unwrap(),
    );

    if real_v.0 == -fake_v.0 {
        a_to_target.0 = -a_to_target.0;
    }
    if real_v.1 == -fake_v.1 {
        a_to_target.1 = -a_to_target.1;
    }

    let (x, y) = (
        a.0.0.checked_add_signed(a_to_target.0).unwrap(),
        a.0.1.checked_add_signed(a_to_target.1).unwrap(),
    );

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
