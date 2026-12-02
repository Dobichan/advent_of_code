use std::fmt::Display;

use crate::AoCSolution;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    SIZE,
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Illegal character in input"),
        }
    }
}

const STEPS: [[u32; Color::SIZE as usize]; Color::SIZE as usize] = [
    // from red to
    // Red, Orange, Yellow, Green, Blue, Violet
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

#[derive(Default)]
pub struct Solution {}

impl AoCSolution for Solution {
    type Parsed = Vec<Color>;

    fn parse(&self, input: &str) -> Self::Parsed {
        input.trim().chars().map(|c| c.into()).collect()
    }

    fn part1(&self, data: &Self::Parsed) -> impl Display {
        STEPS[Color::Red as usize][data[0] as usize]
            + data
                .windows(2)
                .map(|color| STEPS[color[0] as usize][color[1] as usize])
                .sum::<u32>()
    }

    fn part2(&self, data: &Self::Parsed) -> impl Display {
        let mut rearranged_data = Vec::with_capacity(data.len());

        for c in [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ] {
            for _ in 0..data.iter().filter(|&a| *a == c).count() {
                rearranged_data.push(c);
            }
        }

        STEPS[Color::Red as usize][rearranged_data[0] as usize]
            + rearranged_data
                .windows(2)
                .map(|color| STEPS[color[0] as usize][color[1] as usize])
                .sum::<u32>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT1: &str = r"roygbv";
    const EXAMPLE_INPUT2: &str = r"vbgyor";
    const EXAMPLE_INPUT3: &str = r"vvvvvv";

    const EXAMPLE_INPUT4: &str = r"rybryb";
    const EXAMPLE_INPUT5: &str = r"vrvbvg";
    const EXAMPLE_INPUT6: &str = r"groovyyoyo";
    const EXAMPLE_INPUT7: &str = r"roygbvroygbvroygbv";

    #[test]
    fn test_part1() {
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT1), "11");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT2), "30");
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT3), "35");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT4), "32");
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT5), "33");
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT6), "55");
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT7), "103");
    }
}
