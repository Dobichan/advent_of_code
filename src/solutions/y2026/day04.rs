use std::fmt::Display;

use crate::{AoCSolution, parsing::input_lines};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

#[derive(Default)]
pub struct Solution {}

fn barcode_repeats(barcode: &[Color], stride: usize) -> bool {
    let mut test_pattern = vec![Color::Unknown; stride];
    for (i, color) in barcode.iter().enumerate() {
        if *color == Color::Unknown {
            continue;
        }

        let test_color = test_pattern[i % stride];
        if test_color == Color::Unknown {
            test_pattern[i % stride] = *color;
        } else if test_color != *color {
            return false;
        }
    }
    true
}

fn shortest_pattern(barcode: &[Color]) -> usize {
    for test_stride in 1..=barcode.len() {
        if barcode_repeats(barcode, test_stride) {
            return test_stride;
        }
    }
    barcode.len()
}

impl AoCSolution for Solution {
    type Parsed = Vec<Vec<Color>>;

    fn parse(&self, input: &str) -> Self::Parsed {
        input_lines(input)
            .map(|l| {
                l.chars()
                    .map(|c| match c {
                        'r' => Color::Red,
                        'o' => Color::Orange,
                        'y' => Color::Yellow,
                        'g' => Color::Green,
                        'b' => Color::Blue,
                        'v' => Color::Violet,
                        '?' => Color::Unknown,
                        _ => panic!("illegal color in input"),
                    })
                    .collect()
            })
            .collect()
    }

    fn part1(&self, data: &Self::Parsed) -> impl Display {
        let mut result = 0;
        for barcode in data {
            result += shortest_pattern(barcode);
        }
        result
    }

    fn part2(&self, data: &Self::Parsed) -> impl Display {
        let data = data.concat();
        shortest_pattern(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT1: &str = r"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const EXAMPLE_INPUT2: &str = r"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part1() {
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT1), "16");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT2), "16");
    }
}
