use eyre::{OptionExt, ensure};
use itertools::Itertools;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::num::NonZeroUsize;
use std::ops::AddAssign;

pub fn solve_part(content: &str) -> eyre::Result<usize> {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
    struct Coord {
        x: usize,
        y: usize,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
    struct Square {
        top_left: Coord,
        length: NonZeroUsize,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
                        x: char_index,
                        y: line_index,
                    };
                    (coord, cell)
                })
        })
        .collect();
    let grid_size = grid.last_key_value().ok_or_eyre("empty map?")?.0;
    ensure!(grid_size.x > 0);
    ensure!(grid_size.y > 0);
    let trees: BTreeSet<Coord> = grid
        .iter()
        .filter_map(|(coord, cell)| (*cell == Cell::Tree).then_some(*coord))
        .collect();
    let mut squares: BTreeSet<Square> = Default::default();
    for top_left in trees.iter().cloned() {
        for offset in 1..=(grid_size.x-top_left.x) {
            let (Some(_top_right), Some(_bottom_left), Some(_bottom_right)) = (
                trees.get(&Coord {
                    x: top_left.x + offset,
                    y: top_left.y,
                }),
                trees.get(&Coord {
                    x: top_left.x,
                    y: top_left.y + offset,
                }),
                trees.get(&Coord {
                    x: top_left.x + offset,
                    y: top_left.y + offset,
                }),
            ) else {
                continue;
            };
            ensure!(squares.insert(Square {
                top_left,
                length: (offset + 1).try_into()?,
            }));
        }
    }
    Ok(squares.len())
}

#[cfg(test)]
mod tests {
    use crate::part1::solve_part;


    fn assert_square_count(map: &str, expected: usize) {
        let actual =
            solve_part(map).unwrap_or_else(|err| panic!("Could not count squares in:\n{map}\n{err}"));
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

        for map in maps {
            assert_square_count(map, 1);
        }
    }

    #[test]
    fn counts_two_squares() {
        let maps = [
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

        for map in maps {
            assert_square_count(map, 2);
        }
    }

    #[test]
    fn counts_squares_of_different_sizes() {
        let map = "#.#.#
.....
#.#.#
.....
#.#.#";

        assert_square_count(map, 5);
    }

    #[test]
    fn counts_squares_in_a_full_grid() {
        let map = "#####
#####
#####
#####
#####";

        assert_square_count(map, 30);
    }
}
