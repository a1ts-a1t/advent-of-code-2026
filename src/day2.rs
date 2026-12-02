use std::{collections::HashMap, fs::read_to_string, iter};

use itertools::Itertools;

#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryInto<Color> for char {
    type Error = ();

    fn try_into(self) -> Result<Color, Self::Error> {
        match self {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(()),
        }
    }
}

pub fn part1() {
    let body = read_to_string("inputs/day2.txt").unwrap();
    let colors = body
        .chars()
        .into_iter()
        .filter_map(|c| TryInto::<Color>::try_into(c).ok());

    let distance_lookup_table = HashMap::<(Color, Color), u64>::from_iter([
        ((Color::Red, Color::Orange), 1),
        ((Color::Red, Color::Yellow), 2),
        ((Color::Red, Color::Green), 3),
        ((Color::Red, Color::Blue), 4),
        ((Color::Red, Color::Violet), 5),
        ((Color::Red, Color::Red), 6),
        ((Color::Orange, Color::Yellow), 1),
        ((Color::Orange, Color::Green), 2),
        ((Color::Orange, Color::Blue), 3),
        ((Color::Orange, Color::Violet), 4),
        ((Color::Orange, Color::Red), 5),
        ((Color::Orange, Color::Orange), 6),
        ((Color::Yellow, Color::Green), 1),
        ((Color::Yellow, Color::Blue), 2),
        ((Color::Yellow, Color::Violet), 3),
        ((Color::Yellow, Color::Red), 4),
        ((Color::Yellow, Color::Orange), 5),
        ((Color::Yellow, Color::Yellow), 6),
        ((Color::Green, Color::Blue), 1),
        ((Color::Green, Color::Violet), 2),
        ((Color::Green, Color::Red), 3),
        ((Color::Green, Color::Orange), 4),
        ((Color::Green, Color::Yellow), 5),
        ((Color::Green, Color::Green), 6),
        ((Color::Blue, Color::Violet), 1),
        ((Color::Blue, Color::Red), 2),
        ((Color::Blue, Color::Orange), 3),
        ((Color::Blue, Color::Yellow), 4),
        ((Color::Blue, Color::Green), 5),
        ((Color::Blue, Color::Blue), 6),
        ((Color::Violet, Color::Red), 1),
        ((Color::Violet, Color::Orange), 2),
        ((Color::Violet, Color::Yellow), 3),
        ((Color::Violet, Color::Green), 4),
        ((Color::Violet, Color::Blue), 5),
        ((Color::Violet, Color::Violet), 6),
    ]);

    let ans = iter::once(Color::Red)
        .chain(colors)
        .tuple_windows()
        .map(|pair| *distance_lookup_table.get(&pair).unwrap())
        .sum::<u64>();

    print!("Part 1 answer: {}", ans);
}

pub fn part2() {
    let body = read_to_string("inputs/day2.txt").unwrap();
    let colors = body
        .chars()
        .into_iter()
        .filter_map(|c| TryInto::<Color>::try_into(c).ok());

    let mut frequencies = HashMap::<Color, u64>::from_iter([(Color::Red, 1)]);
    for color in colors {
        let entry = frequencies.entry(color);
        entry.and_modify(|e| *e += 1).or_insert(1);
    }

    let distance_lookup_table = HashMap::<(Color, Color), u64>::from_iter([
        ((Color::Red, Color::Orange), 1),
        ((Color::Red, Color::Yellow), 2),
        ((Color::Red, Color::Green), 3),
        ((Color::Red, Color::Blue), 4),
        ((Color::Red, Color::Violet), 5),
        ((Color::Red, Color::Red), 6),
        ((Color::Yellow, Color::Orange), 5),
        ((Color::Green, Color::Orange), 4),
        ((Color::Green, Color::Yellow), 5),
        ((Color::Blue, Color::Orange), 3),
        ((Color::Blue, Color::Yellow), 4),
        ((Color::Blue, Color::Green), 5),
        ((Color::Violet, Color::Orange), 2),
        ((Color::Violet, Color::Yellow), 3),
        ((Color::Violet, Color::Green), 4),
        ((Color::Violet, Color::Blue), 5),
    ]);

    let mut distance = 0u64;
    let mut color_order = [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ]
    .into_iter();

    while let Some(color) = color_order.next() {
        if let Some(count) = frequencies.get(&color) {
            distance += (*count - 1) * 6;
            distance += *color_order
                .clone()
                .find(|c| frequencies.get(&c).is_some())
                .and_then(|c| distance_lookup_table.get(&(color, c)))
                .unwrap_or(&0u64);
        };
    }
    print!("Part 2 answer: {}", distance);
}
