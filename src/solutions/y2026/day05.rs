use std::{collections::HashSet, fmt::Display};

use crate::AoCSolution;

#[derive(Debug)]
pub enum Button {
    Skip,
    Number(usize),
    Mul(usize),
    Div(usize),
    Swap(char, char),
    Oct,
    Backspace,
}

fn modify_display(old_number: usize, button: &Button) -> usize {
    let ret = match button {
        Button::Number(a) => old_number * 10 + a,
        Button::Mul(a) => old_number * a,
        Button::Div(a) => old_number / a,
        Button::Skip => old_number,
        Button::Swap(a, b) => {
            let temp = old_number.to_string();
            let temp = temp.replace(*a, &b.to_string());
            temp.parse().unwrap()
        }
        Button::Backspace => old_number / 10,
        Button::Oct => {
            let temp = format!("{:o}", old_number);
            temp.parse().unwrap()
        }
    };
    if ret > 9999 {
        return old_number;
    }
    ret
}

#[derive(Default)]
pub struct Solution {}

impl AoCSolution for Solution {
    type Parsed = Vec<Button>;

    fn parse(&self, input: &str) -> Self::Parsed {
        let mut ret: Vec<Button> = vec![Button::Skip];
        ret.extend(
            input
                .trim()
                .split(' ')
                .map(|e| &e[1..e.len() - 1])
                .map(|e| {
                    if e.len() == 1 {
                        Button::Number(e.parse().unwrap())
                    } else if let Some(a) = e.strip_prefix('*') {
                        Button::Mul(a.parse().unwrap())
                    } else if let Some(a) = e.strip_prefix('/') {
                        Button::Div(a.parse().unwrap())
                    } else if e.starts_with("oct") {
                        Button::Oct
                    } else if e.starts_with("bksp") {
                        Button::Backspace
                    } else {
                        let a = e[..1].parse().unwrap();
                        let b = e[3..].parse().unwrap();
                        Button::Swap(a, b)
                    }
                }),
        );

        ret
    }

    fn part1(&self, data: &Self::Parsed) -> impl Display {
        let mut possible_numbers: HashSet<usize> = HashSet::new();
        possible_numbers.insert(0);

        for _ in 0..3 {
            let mut next: HashSet<usize> = HashSet::new();
            for num in &possible_numbers {
                for button in data {
                    next.insert(modify_display(*num, button));
                }
            }
            possible_numbers.extend(next);
        }
        // for i in 0..data.len() {
        //     for j in 0..data.len() {
        //         for k in 0..data.len() {
        //             let mut display: usize = 0;
        //             display = modify_display(display, &data[i]);
        //             display = modify_display(display, &data[j]);
        //             display = modify_display(display, &data[k]);
        //             possible_numbers.insert(display);
        //         }
        //     }
        // }
        possible_numbers.iter().sum::<usize>()
    }

    fn part2(&self, data: &Self::Parsed) -> impl Display {
        let mut possible_numbers: HashSet<usize> = HashSet::new();
        possible_numbers.insert(0);

        let mut possible_to_extend = vec![0];
        while let Some(value) = possible_to_extend.pop() {
            for button in data {
                let new_display = modify_display(value, button);
                if possible_numbers.insert(new_display) {
                    possible_to_extend.push(new_display);
                }
            }
        }

        possible_numbers.iter().sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r"
[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(Solution::default().solve1(EXAMPLE_INPUT), "4268");
    }

    #[test]
    fn test_part2() {
        assert_eq!(Solution::default().solve2(EXAMPLE_INPUT), "35332647");
    }
}
