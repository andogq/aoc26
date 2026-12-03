use std::collections::BTreeSet;

pub fn part1(input: &str) -> usize {
    let map: BTreeSet<(usize, usize)> = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x, y))
        })
        .collect();

    map.iter()
        .cloned()
        // Make pairs.
        .flat_map(|(tx, ty)| map.iter().cloned().map(move |b| ((tx, ty), b)))
        // Bottom corner must be after top corner.
        .filter(move |((tx, ty), (bx, by))| *bx > *tx && *by > *ty)
        // Must be square.
        .filter(|((tx, ty), (bx, by))| *bx - *tx == *by - *ty)
        // Must have other corners.
        .filter(|((tx, ty), (bx, by))| map.contains(&(*tx, *by)) && map.contains(&(*bx, *ty)))
        .count()
}

pub fn part2(input: &str) -> usize {
    let map: BTreeSet<(usize, usize)> = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x, y))
        })
        .collect();

    map.iter()
        .cloned()
        // Make pairs.
        .flat_map(|(tx, ty)| map.iter().cloned().map(move |b| ((tx, ty), b)))
        // Bottom corner must be after top corner.
        .filter(|((tx, ty), (bx, by))| *bx >= *tx && *by >= *ty)
        .filter(|((tx, ty), (bx, by))| {
            let dx = bx.checked_signed_diff(*tx).unwrap();
            let dy = by.checked_signed_diff(*ty).unwrap();

            [(*tx, *ty), (*bx, *by)].into_iter().all(|(x, y)| {
                let (Some(px), Some(py)) = (x.checked_sub_signed(dy), y.checked_add_signed(dx))
                else {
                    return false;
                };
                (px > x || py > y) && map.contains(&(px, py))
            })
        })
        .count()
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const ONE_SQUARE: &[&str] = &[
        "#...#
.....
.....
.....
#...#",
        ".#..#
.....
.....
.#..#
.....",
        ".....
.....
.##..
.##..
.....",
        "#.###
.##.#
##.##
.#.#.
.##.#",
    ];
    const TWO_SQUARES: &[&str] = &[
        "#..#
.##.
.##.
#..#",
        "#...#
.....
..#.#
.....
#.#.#",
        "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        ".##..
.##.#
.....
#.##.
..##.",
    ];

    const FIVE_SQUARES: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const THIRTY_SQUARES: &str = "#####
#####
#####
#####
#####";

    #[rstest]
    #[case(ONE_SQUARE[0], 1)]
    #[case(ONE_SQUARE[1], 1)]
    #[case(ONE_SQUARE[2], 1)]
    #[case(ONE_SQUARE[3], 1)]
    #[case(TWO_SQUARES[0], 2)]
    #[case(TWO_SQUARES[1], 2)]
    #[case(TWO_SQUARES[2], 2)]
    #[case(TWO_SQUARES[3], 2)]
    #[case(FIVE_SQUARES, 5)]
    #[case(THIRTY_SQUARES, 30)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    const ONE_SQUARE_ROTATED: &[&str] = &[
        "#...#
.....
.....
.....
#...#",
        ".#...
....#
.....
#....
...#.",
        "..#..
.....
#...#
.....
..#..",
        "....#..
.......
#......
.......
......#
.......
..#....",
    ];

    const FIVE_SQUARES_ROTATED: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const SIX_SQUARES_ROTATED: &[&str] = &[
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
    ];

    const MANY_SQUARES_ROTATED: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[rstest]
    #[case(ONE_SQUARE_ROTATED[0], 1)]
    #[case(ONE_SQUARE_ROTATED[1], 1)]
    #[case(ONE_SQUARE_ROTATED[2], 1)]
    #[case(ONE_SQUARE_ROTATED[3], 1)]
    #[case(FIVE_SQUARES_ROTATED, 5)]
    #[case(SIX_SQUARES_ROTATED[0], 6)]
    #[case(SIX_SQUARES_ROTATED[1], 6)]
    #[case(MANY_SQUARES_ROTATED, 196)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
