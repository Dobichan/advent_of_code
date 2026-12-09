use std::fmt::Display;

use crate::{AoCSolution, grid::Grid, point::Point};

#[derive(Default)]
pub struct Solution {}

impl AoCSolution for Solution {
    type Parsed = Grid<char>;

    fn parse(&self, input: &str) -> Self::Parsed {
        input.parse().unwrap()
    }

    fn part1(&self, data: &Self::Parsed) -> impl Display {
        let w = data.width() as isize;
        let is_square_corner = |p: Point| data.get(p) == Some('#');

        let mut res = 0;

        for p0 in data.find_all('#') {
            for dx in 1..w - p0.x {
                let forward_move = Point::new(dx, 0); // Right side
                let down_move = forward_move.rotate_right(); // Rotated and now points down

                if is_square_corner(p0 + forward_move)
                    && is_square_corner(p0 + forward_move + down_move)
                    && is_square_corner(p0 + down_move)
                {
                    res += 1;
                }
            }
        }

        res
    }

    fn part2(&self, data: &Self::Parsed) -> impl Display {
        let w = data.width() as isize;
        let h = data.height() as isize;

        let is_square_corner = |p: Point| data.get(p) == Some('#');

        let mut res = 0;

        for p0 in data.find_all('#') {
            for dx in 1..w - p0.x {
                for dy in 0..h - p0.y {
                    let forward_move = Point::new(dx, dy);
                    let down_move = forward_move.rotate_right();

                    if is_square_corner(p0 + forward_move)
                        && is_square_corner(p0 + forward_move + down_move)
                        && is_square_corner(p0 + down_move)
                    {
                        res += 1;
                    }
                }
            }
        }

        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT_A1: &str = r"
#...#
.....
.....
.....
#...#";

    const EXAMPLE_INPUT_A2: &str = r"
.#..#
.....
.....
.#..#
.....";

    const EXAMPLE_INPUT_A3: &str = r"
.....
.....
.##..
.##..
.....";

    const EXAMPLE_INPUT_A4: &str = r"
#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_INPUT_A5: &str = r"
#..#
.##.
.##.
#..#";

    const EXAMPLE_INPUT_A6: &str = r"
#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE_INPUT_A7: &str = r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE_INPUT_A8: &str = r"
#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE_INPUT_A9: &str = r"
#####
#####
#####
#####
#####";

    const EXAMPLE_INPUT_B1: &str = r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const EXAMPLE_INPUT_B2: &str = r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

    const EXAMPLE_INPUT_B3: &str = r"
#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_INPUT_B4: &str = r"
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part1() {
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A1), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A2), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A3), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A4), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A5), "2");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A6), "2");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A7), "2");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A8), "5");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT_A9), "30");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT_B1), "6");
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT_B2), "6");
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT_B3), "5");
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT_B4), "196");
    }
}
