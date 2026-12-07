use std::fmt::Display;

use crate::{AoCSolution, direction::Direction, grid::Grid, point::Point};

#[derive(Default)]
pub struct Solution {}

impl AoCSolution for Solution {
    type Parsed = Grid<char>;

    fn parse(&self, input: &str) -> Self::Parsed {
        input.parse().unwrap()
    }

    fn part1(&self, data: &Self::Parsed) -> impl Display {
        let mut rows: Vec<Vec<isize>> = vec![Vec::new(); data.height()];
        for p in data.find_all('#') {
            rows[p.y as usize].push(p.x);
        }

        let down = Direction::South.delta();

        let mut res = 0;

        // Get the list of all '#'s line by line
        for (y, xs) in rows.iter().enumerate() {
            let y = y as isize;

            for (i, &x1) in xs.iter().enumerate() {
                // Check remaining x pos right of the current one
                for &x2 in &xs[i + 1..] {
                    let distance = x2 - x1;
                    let left = Point::new(x1, y);
                    let right = Point::new(x2, y);

                    if data.get(left + down * distance) == Some('#')
                        && data.get(right + down * distance) == Some('#')
                    {
                        res += 1;
                    }
                }
            }
        }
        res
    }

    fn part2(&self, data: &Self::Parsed) -> impl Display {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT1: &str = r"
#...#
.....
.....
.....
#...#";

    const EXAMPLE_INPUT2: &str = r"
.#..#
.....
.....
.#..#
.....";

    const EXAMPLE_INPUT3: &str = r"
.....
.....
.##..
.##..
.....";

    const EXAMPLE_INPUT4: &str = r"
#.###
.##.#
##.##
.#.#.
.##.#";

    const EXAMPLE_INPUT5: &str = r"
#..#
.##.
.##.
#..#";

    const EXAMPLE_INPUT6: &str = r"
#...#
.....
..#.#
.....
#.#.#";

    const EXAMPLE_INPUT7: &str = r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";

    const EXAMPLE_INPUT8: &str = r"
#.#.#
.....
#.#.#
.....
#.#.#";

    const EXAMPLE_INPUT9: &str = r"
#####
#####
#####
#####
#####";

    #[test]
    fn test_part1() {
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT1), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT2), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT3), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT4), "1");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT5), "2");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT6), "2");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT7), "2");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT8), "5");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT9), "30");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT1), "");
    }
}
