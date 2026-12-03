use derive_more::{Add, Sub};
use eyre::{OptionExt, ensure};
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;
use std::num::NonZeroUsize;
use std::ops::AddAssign;

pub fn solve_part(content: &str) -> eyre::Result<usize> {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Ord, PartialOrd, Add, Sub, Hash)]
    struct Coord {
        x: isize,
        y: isize,
    }
    #[derive(Debug, Clone, Copy, Eq)]
    struct Square {
        corner_1: Coord,
        corner_2: Coord,
        corner_3: Coord,
        corner_4: Coord,
    }
    impl Hash for Square {
        fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
            let mut corners = [self.corner_1, self.corner_2, self.corner_3, self.corner_4];
            corners.sort();
            corners.hash(state);
        }
    }
    impl PartialEq for Square {
        fn eq(&self, other: &Self) -> bool {
            let mut corners1 = [self.corner_1, self.corner_2, self.corner_3, self.corner_4];
            let mut corners2 = [other.corner_1, other.corner_2, other.corner_3, other.corner_4];
            corners1.sort();
            corners2.sort();
            corners1 == corners2
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Cell {
        Tree,
        Dirt,
    }
    let grid: BTreeMap<Coord, Cell> = content
        .lines()
        .enumerate()
        .flat_map(|(line_index, line_content)| {
            line_content
                .chars()
                .enumerate()
                .map(move |(char_index, char)| {
                    let cell = match char {
                        '#' => Cell::Tree,
                        '.' => Cell::Dirt,
                        _ => unreachable!("Got illegal {char}"),
                    };
                    let coord = Coord {
                        x: char_index as isize,
                        y: line_index as isize,
                    };
                    (coord, cell)
                })
        })
        .collect();
    let grid_size = grid.last_key_value().ok_or_eyre("empty map?")?.0;
    ensure!(grid_size.x > 0);
    ensure!(grid_size.y > 0);
    ensure!(grid_size.x == grid_size.y);
    let trees: BTreeSet<Coord> = grid
        .iter()
        .filter_map(|(coord, cell)| (*cell == Cell::Tree).then_some(*coord))
        .collect();
    let mut squares: HashSet<Square> = Default::default();
    for top_left in trees.iter().cloned() {
        for top_right in trees
            .iter()
            .cloned()
            .filter(|top_right| *top_right != top_left)
        {
            let dist = top_right - top_left;
            let bottom_left = top_left
                + Coord {
                    x: -dist.y,
                    y: dist.x,
                };
            let bottom_right = bottom_left + dist;
            if trees.get(&bottom_left).is_none() {
                continue;
            }
            if trees.get(&bottom_right).is_none() {
                continue;
            }
            squares.insert(Square {
                corner_1: top_left,
                corner_2: top_right,
                corner_3: bottom_left,
                corner_4: bottom_right,
            });
        }
    }
    Ok(squares.len())
}

#[cfg(test)]
mod tests {
    use super::solve_part;

    fn assert_square_count(map: &str, expected: usize) {
        let actual = solve_part(map)
            .unwrap_or_else(|err| panic!("Could not count squares in:\n{map}\n{err}"));
        assert_eq!(actual, expected, "Unexpected square count for:\n{map}");
    }

    #[test]
    fn counts_one_square() {
        let maps = [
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

        for map in maps {
            assert_square_count(map, 1);
        }
    }

    #[test]
    fn counts_six_squares() {
        let maps = [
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

        for map in maps {
            assert_square_count(map, 6);
        }
    }

    #[test]
    fn counts_five_squares_with_mixed_rotations() {
        let map = "#.###
.##.#
##.##
.#.#.
.##.#";

        assert_square_count(map, 5);
    }

    #[test]
    fn counts_squares_in_a_full_grid() {
        let map = "#######
#######
#######
#######
#######
#######
#######";

        assert_square_count(map, 196);
    }
}
