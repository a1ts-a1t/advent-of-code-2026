use std::{collections::HashSet, fs::read_to_string};

use regex::Regex;

#[derive(Debug, Copy, Clone)]
enum Button {
    AppendDigit(u64),
    MulBy(u64),
    DivBy(u64),
    SwapDigits(u64, u64),
    Oct,
    Bksp,
}

impl Into<Button> for &str {
    fn into(self) -> Button {
        if self.trim() == "[oct]" {
            return Button::Oct;
        }

        if self.trim() == "[bksp]" {
            return Button::Bksp;
        }

        if let Some(caps) = Regex::new(r"\[(\d)\]").unwrap().captures(self) {
            return Button::AppendDigit(caps[1].parse().unwrap());
        }

        if let Some(caps) = Regex::new(r"\[\*(\d)\]").unwrap().captures(self) {
            return Button::MulBy(caps[1].parse().unwrap());
        }

        if let Some(caps) = Regex::new(r"\[\/(\d)\]").unwrap().captures(self) {
            return Button::DivBy(caps[1].parse().unwrap());
        }

        if let Some(caps) = Regex::new(r"\[(\d)->(\d)\]").unwrap().captures(self) {
            let a = caps[1].parse().unwrap();
            let b = caps[2].parse().unwrap();
            return Button::SwapDigits(a, b);
        }

        panic!("unable to parse {}", self)
    }
}

impl Button {
    fn apply(&self, n: u64) -> u64 {
        match self {
            Button::AppendDigit(digit) => n * 10 + digit,
            Button::MulBy(digit) => n * digit,
            Button::DivBy(digit) => n / digit,
            Button::SwapDigits(a, b) => {
                if n == 0 && *a == 0 {
                    return *b;
                }
                let mut digits = vec![];
                let mut counter = n;

                while counter > 0 {
                    let digit = counter % 10;
                    if digit == *a {
                        digits.push(*b);
                    } else {
                        digits.push(digit);
                    }
                    counter /= 10;
                }

                digits.iter().rev().fold(0, |acc, digit| 10 * acc + digit)
            }
            Button::Oct => {
                let mut digits = vec![];
                let mut counter = n;

                while counter > 0 {
                    let digit = counter % 8;
                    digits.push(digit);
                    counter /= 8;
                }

                digits.iter().rev().fold(0, |acc, digit| 10 * acc + digit)
            }
            Button::Bksp => n / 10,
        }
    }
}

pub fn part1() {
    let buttons: Vec<Button> = read_to_string("inputs/day5.txt")
        .unwrap()
        .split(" ")
        .map(|s| Into::<Button>::into(s))
        .collect();

    let mut distinct_ns = HashSet::<u64>::from_iter([0]);
    let mut ns: Vec<u64> = vec![0];
    let mut next_ns: Vec<u64> = vec![];

    for _ in 0..3 {
        for n in ns.iter() {
            for button in buttons.iter() {
                let next_n = button.apply(*n);
                if distinct_ns.contains(&next_n) {
                    continue;
                }

                distinct_ns.insert(next_n);
                next_ns.push(next_n);
            }
        }

        ns = next_ns.clone();
        next_ns.clear();
    }

    let sum: u64 = distinct_ns.iter().sum();
    print!("Part 1 answer: {}", sum);
}

pub fn part2() {
    let buttons: Vec<Button> = read_to_string("inputs/day5.txt")
        .unwrap()
        .split(" ")
        .map(|s| Into::<Button>::into(s))
        .collect();

    let mut distinct_ns = HashSet::<u64>::from_iter([0]);
    let mut ns: Vec<u64> = vec![0];
    let mut next_ns = HashSet::<u64>::new();

    loop {
        for n in ns.iter() {
            for button in buttons.iter() {
                let next_n = button.apply(*n);

                if next_n >= 10000 {
                    continue;
                }

                if distinct_ns.contains(&next_n) {
                    continue;
                }

                distinct_ns.insert(next_n);
                next_ns.insert(next_n);
            }
        }

        if next_ns.is_empty() {
            break;
        }

        ns = next_ns.iter().cloned().collect();
        next_ns.clear();
    }

    let sum: u64 = distinct_ns.iter().sum();
    print!("Part 2 answer: {}", sum);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append() {
        let button: Button = "[6]".into();
        assert_eq!(6, button.apply(0));
        assert_eq!(66, button.apply(6));
    }

    #[test]
    fn test_mul_by() {
        let button: Button = "[*6]".into();
        assert_eq!(0, button.apply(0));
        assert_eq!(36, button.apply(6));
    }

    #[test]
    fn test_div_by() {
        let button: Button = "[/6]".into();
        assert_eq!(0, button.apply(0));
        assert_eq!(6, button.apply(36));
        assert_eq!(5, button.apply(35));
    }

    #[test]
    fn test_bksp() {
        let button: Button = "[bksp]".into();
        assert_eq!(0, button.apply(0));
        assert_eq!(0, button.apply(1));
        assert_eq!(3, button.apply(35));
    }

    #[test]
    fn test_swap() {
        let button: Button = "[1->8]".into();
        assert_eq!(808, button.apply(101));
        assert_eq!(0, button.apply(0));

        let button: Button = "[0->3]".into();
        assert_eq!(333, button.apply(300));
        assert_eq!(3, button.apply(0));
    }

    #[test]
    fn test_oct() {
        let button: Button = "[oct]".into();
        assert_eq!(173, button.apply(123));
        assert_eq!(0, button.apply(0));
        assert_eq!(255, button.apply(173));
    }
}
