use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Display,
};

use Direction::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Direction {
    Up = 1 << 1,
    Down = 1 << 2,
    Left = 1 << 3,
    Right = 1 << 4,
}
impl Direction {
    fn directions() -> [Self; 4] {
        [Self::Up, Self::Down, Self::Left, Self::Right]
    }

    fn mirror(&self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn delta(&self) -> (isize, isize) {
        match self {
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
        }
    }
}

#[derive(Clone, Debug)]
struct TileInfo {
    char: char,
    base_time: usize,
}
impl TileInfo {
    const fn new(char: char, base_time: usize) -> Self {
        Self { char, base_time }
    }
}

macro_rules! tile {
    ($($direction:ident),* $(,)?) => {
        Tile($($direction as u8 |)* 0)
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile(u8);
impl Tile {
    const TILE_INFO: [(Self, TileInfo); 7] = [
        (tile!(), TileInfo::new('#', 0)),
        (tile!(Up, Down), TileInfo::new('|', 2)),
        (tile!(Left, Right), TileInfo::new('-', 3)),
        (tile!(Down, Right), TileInfo::new('F', 5)),
        (tile!(Down, Left), TileInfo::new('7', 7)),
        (tile!(Up, Right), TileInfo::new('L', 11)),
        (tile!(Up, Left), TileInfo::new('J', 13)),
    ];

    fn from_directions(directions: impl IntoIterator<Item = Direction>) -> Self {
        Self(
            directions
                .into_iter()
                .fold(0, |tile, direction| tile | direction as u8),
        )
    }

    fn directions(&self) -> impl Iterator<Item = Direction> {
        Direction::directions()
            .into_iter()
            .filter(|direction| self.connects_to(*direction))
    }

    fn connects_to(&self, direction: Direction) -> bool {
        let direction = direction as u8;
        (self.0 & direction) == direction
    }

    fn base_time(&self) -> usize {
        Self::TILE_INFO
            .iter()
            .find(|(direction, _)| self == direction)
            .map(|(_, info)| info.base_time)
            .unwrap_or(0)
    }
}
impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        Self::TILE_INFO
            .iter()
            .find(|(_, info)| info.char == c)
            .map(|(tile, _)| *tile)
            .ok_or(())
    }
}
impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = Self::TILE_INFO
            .iter()
            .find(|(direction, _)| self == direction)
            .map(|(_, info)| info.char)
            .unwrap();
        write!(f, "{char}")
    }
}

fn print_board(map: &BTreeMap<(usize, usize), Tile>, bounds: (usize, usize)) {
    for y in 0..bounds.1 {
        for x in 0..bounds.0 {
            if let Some(tile) = map.get(&(x, y)) {
                print!("{tile}");
            } else {
                print!(".");
            }
        }
        println!();
    }
}

pub fn part1(input: &str) -> usize {
    let (mut map, mut unknown, bounds) = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, char)| ((x, y), Tile::try_from(char).ok()))
        })
        .fold(
            (BTreeMap::new(), Vec::new(), (0, 0)),
            |(mut map, mut unknown, (max_x, max_y)), ((x, y), tile)| {
                match tile {
                    Some(tile) => {
                        map.insert((x, y), tile);
                    }
                    None => {
                        unknown.push((x, y));
                    }
                }
                (map, unknown, (max_x.max(x), max_y.max(y)))
            },
        );
    let bounds = (bounds.0 + 1, bounds.1 + 1);

    let mut retry = Vec::new();
    loop {
        let mut solved = 0;

        while let Some(coord) = unknown.pop() {
            let directions_iter = Direction::directions().into_iter().filter_map(|direction| {
                let (dx, dy) = direction.delta();
                let (Some(x), Some(y)) = (
                    coord.0.checked_add_signed(dx).filter(|x| *x < bounds.0),
                    coord.1.checked_add_signed(dy).filter(|y| *y < bounds.1),
                ) else {
                    return None;
                };

                let Some(tile) = map.get(&(x, y)) else {
                    // In bounds, but unknown, so can connect.
                    return Some((direction, None));
                };

                tile.connects_to(direction.mirror())
                    .then_some((direction, Some(tile)))
            });

            let mut tile_directions = vec![];
            let mut directions = vec![];
            for (direction, tile) in directions_iter {
                directions.push(direction);

                if tile.is_some() {
                    tile_directions.push(direction);
                }
            }

            let tile = if tile_directions.len() == 2 {
                Some(Tile::from_directions([
                    tile_directions[0],
                    tile_directions[1],
                ]))
            } else if directions.len() == 2 {
                Some(Tile::from_directions([directions[0], directions[1]]))
            } else {
                None
            };

            let Some(tile) = tile else {
                retry.push(coord);
                continue;
            };
            map.insert(coord, tile);

            solved += 1;
        }

        if solved == 0 {
            break;
        }

        std::mem::swap(&mut retry, &mut unknown);
    }

    map.into_iter()
        .map(|((x, y), tile)| tile.base_time() * (1 + y + 1000 * x))
        .sum()
}

pub fn part2(input: &str) -> usize {
    let (mut map, mut unknown, bounds) = input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, char)| ((x, y), Tile::try_from(char).ok()))
        })
        .fold(
            (BTreeMap::new(), Vec::new(), (0, 0)),
            |(mut map, mut unknown, (max_x, max_y)), ((x, y), tile)| {
                match tile {
                    Some(tile) => {
                        map.insert((x, y), tile);
                    }
                    None => {
                        unknown.push((x, y));
                    }
                }
                (map, unknown, (max_x.max(x), max_y.max(y)))
            },
        );
    let bounds = (bounds.0 + 1, bounds.1 + 1);

    // Create and merge loops.
    // let mut loops: Vec<BTreeSet<(usize, usize)>> = Vec::new();
    // for (&(x, y), tile) in &map {
    //     let mut neighbouring_loops = tile
    //         .directions()
    //         .map(|direction| {
    //             let (dx, dy) = direction.delta();
    //             (x.strict_add_signed(dx), y.strict_add_signed(dy))
    //         })
    //         .flat_map(|pos| {
    //             loops
    //                 .iter()
    //                 .enumerate()
    //                 .find(|(_, l)| l.contains(&pos))
    //                 .map(|(i, _)| i)
    //         })
    //         .collect::<Vec<_>>()
    //         .into_iter();
    //
    //     let Some(loop_i) = neighbouring_loops.next() else {
    //         // Create a new loop.
    //         loops.push(BTreeSet::from_iter([(x, y)]));
    //         continue;
    //     };
    //
    //     loops[loop_i].insert((x, y));
    //
    //     for other_loop_i in neighbouring_loops {
    //         let l = loops.remove(other_loop_i);
    //         loops[loop_i].extend(l);
    //     }
    // }

    let mut retry = Vec::new();
    loop {
        let mut solved = 0;

        // Standard solve
        while !unknown.is_empty() {
            while let Some(coord) = unknown.pop() {
                let directions_iter = Direction::directions().into_iter().filter_map(|direction| {
                    let (dx, dy) = direction.delta();
                    let (Some(x), Some(y)) = (
                        coord.0.checked_add_signed(dx).filter(|x| *x < bounds.0),
                        coord.1.checked_add_signed(dy).filter(|y| *y < bounds.1),
                    ) else {
                        return None;
                    };

                    let Some(tile) = map.get(&(x, y)) else {
                        // In bounds, but unknown, so can connect.
                        return Some((direction, None));
                    };

                    tile.connects_to(direction.mirror())
                        .then_some((direction, Some(tile)))
                });

                let mut tile_directions = vec![];
                let mut directions = vec![];
                for (direction, tile) in directions_iter {
                    directions.push(direction);

                    if tile.is_some() {
                        tile_directions.push(direction);
                    }
                }

                let tile = if tile_directions.len() == 2 {
                    Some(Tile::from_directions(tile_directions))
                } else if directions.len() == 2 {
                    Some(Tile::from_directions(directions))
                } else {
                    None
                };

                let Some(tile) = tile else {
                    retry.push(coord);
                    continue;
                };
                map.insert(coord, tile);

                solved += 1;
            }
        }

        'retry: for (x, y) in std::mem::take(&mut retry) {
            let neighbours = Direction::directions()
                .into_iter()
                .filter_map(|direction| {
                    let (dx, dy) = direction.delta();

                    // Make sure it connects in bounds.
                    let x = x.checked_add_signed(dx).filter(|x| *x < bounds.0);
                    let y = y.checked_add_signed(dy).filter(|y| *y < bounds.1);

                    Some(((x?, y?), direction))
                })
                .collect::<Vec<_>>();

            // One neighbouring tile is required.
            let tile_neighbours = neighbours
                .iter()
                .filter_map(|(pos, direction)| {
                    let tile = map.get(pos)?;
                    if !tile.connects_to(direction.mirror()) {
                        return None;
                    }
                    Some((
                        *pos,
                        *direction,
                        // The exit of this tile, which is the only direction that's not connected
                        // to the input.
                        // tile.directions().find(|d| *d != direction.mirror())?,))
                        direction.mirror(),
                    ))
                })
                .collect::<Vec<_>>();
            if tile_neighbours.len() != 1 {
                unknown.push((x, y));
                continue;
            }
            let (tile_pos, here_to_tile, tile_out) = tile_neighbours[0];

            // Trace the tile until it reaches the end.
            let mut pos = tile_pos;
            let mut entry = Some(tile_out);
            while let Some(out) = entry.take() {
                let Some(tile) = map.get(&pos) else {
                    break;
                };

                let direction = tile
                    .directions()
                    .find(|direction| *direction != out)
                    .unwrap();
                let delta = direction.delta();
                pos = (
                    pos.0.strict_add_signed(delta.0),
                    pos.1.strict_add_signed(delta.1),
                );
                entry = Some(direction.mirror());
                if pos == (x, y) {
                    break 'retry;
                }
            }

            let candidates = neighbours
                .iter()
                // Can't already be filled.
                .filter(|(pos, _)| !map.contains_key(pos))
                // Can't be at the end of the trace.
                .filter(|(test_pos, _)| *test_pos != pos)
                .collect::<Vec<_>>();

            if candidates.len() == 1 {
                // This is the second direction for the tile, mark it.
                let tile = Tile::from_directions([here_to_tile, candidates[0].1]);
                map.insert((x, y), tile);
                solved += 1;
            } else {
                unknown.push((x, y));
            }
        }

        if solved == 0 {
            break;
        }
    }

    map.into_iter()
        .map(|((x, y), tile)| tile.base_time() * (1 + y + 1000 * x))
        .sum()
}

#[cfg(test)]
mod test {
    use rstest::rstest;

    const MEDIUM_INPUT: &str = "...#..
......
F...F.
L..7..
......
...#..";

    const TINY_INPUT: &str = "F-7
|#|
L-J";

    const LARGE_INPUT: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const EXTRA_SMALL: &str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    #[rstest]
    #[case::tiny(TINY_INPUT, 50104)]
    #[case::medium(MEDIUM_INPUT, 290521)]
    #[case::large(LARGE_INPUT, 1853455)]
    fn part1(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part1(input);
        assert_eq!(answer, expected);
    }

    #[rstest]
    #[case(EXTRA_SMALL, 662985)]
    #[case(MEDIUM_INPUT, 662985)]
    #[case(LARGE_INPUT, 2663193)]
    fn part2(#[case] input: &str, #[case] expected: usize) {
        let answer = super::part2(input);
        assert_eq!(answer, expected);
    }
}
