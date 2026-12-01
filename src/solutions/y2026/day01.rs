use std::{cmp::Ordering, fmt::Display};

use itertools::Itertools;

use crate::{AoCSolution, parsing::input_lines};

#[derive(Default)]
pub struct Solution {}

fn best3(counts: &[u32], comparison: impl Fn(u32, u32) -> Ordering) -> [usize; 3] {
    counts
        .iter()
        .enumerate()
        .filter(|&(_k, v)| *v > 0)
        .sorted_by(|a, b| comparison(*a.1, *b.1))
        .take(3)
        .map(|(k, _v)| k)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

impl AoCSolution for Solution {
    type Parsed = Vec<u32>;

    fn parse(&self, input: &str) -> Self::Parsed {
        let mut ret = vec![0u32; 1000];
        for l in input_lines(input) {
            let id: usize = l.parse().unwrap();
            ret[id] += 1;
        }
        ret
    }

    fn part1(&self, data: &Self::Parsed) -> impl Display {
        best3(data, |a, b| b.cmp(&a)).iter().product::<usize>()
    }

    fn part2(&self, data: &Self::Parsed) -> impl Display {
        best3(data, |a, b| a.cmp(&b)).iter().product::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT), "186276");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT), "193050");
    }
}
