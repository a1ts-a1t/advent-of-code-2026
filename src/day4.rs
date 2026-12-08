use std::{collections::HashMap, fs::read_to_string};

use itertools::Itertools;

fn get_instruction_length(barcode: String) -> usize {
    // guesses[i] is the best (ie most ?s) substring of len i
    let mut guesses = HashMap::<usize, String>::from_iter([(0, "".to_string())]);

    for (i, c) in barcode.chars().enumerate() {
        guesses.insert(i + 1, format!("{}{}", guesses.get(&i).unwrap(), c));

        // current character can be anything, so everything works
        if c == '?' {
            continue;
        }

        guesses.retain(|guess_len, guess| {
            if *guess_len == 0 {
                return false;
            }

            let char_i = i % guess_len;
            let guess_char = guess.chars().nth(char_i).unwrap();

            if guess_char == c {
                return true;
            }

            // the guess character must accomodate whatever c is
            if guess_char == '?' {
                guess.replace_range(char_i..char_i + 1, &c.to_string());
                return true;
            }

            // the guess of this length doesn't work for the string
            false
        })
    }

    for i in 1..barcode.len() {
        if guesses.keys().contains(&i) {
            return i;
        }
    }

    // this should never happen
    barcode.len()
}

pub fn part1() {
    let answer = read_to_string("inputs/day4.txt")
        .unwrap()
        .lines()
        .map(|barcode| get_instruction_length(barcode.to_string()))
        .sum::<usize>();
    print!("Part 1 answer: {}", answer);
}

pub fn part2() {
    let barcode = read_to_string("inputs/day4.txt").unwrap().replace("\n", "");
    let answer = get_instruction_length(barcode);
    print!("Part 2 answer: {}", answer);
}
