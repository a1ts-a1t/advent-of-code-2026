use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs::read_to_string,
};

#[derive(Ord, Eq, Debug)]
struct Frequency {
    key: u64,
    count: u64,
}

impl Into<Frequency> for (u64, u64) {
    fn into(self) -> Frequency {
        Frequency {
            key: self.0,
            count: self.1,
        }
    }
}

impl PartialEq for Frequency {
    fn eq(&self, other: &Self) -> bool {
        // this is just for heap-sorting
        // key equality doesn't matter
        self.count == other.count
    }
}

impl PartialOrd for Frequency {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.count.partial_cmp(&other.count)
    }
}

pub fn part1() {
    let body = read_to_string("inputs/day1.txt").unwrap();
    let lines: Vec<u64> = body
        .split('\n')
        .filter_map(|str| str.parse::<u64>().ok())
        .collect();

    // map from key to count
    let mut frequencies = HashMap::<u64, u64>::new();

    for key in lines {
        let entry = frequencies.entry(key);
        entry.and_modify(|e| *e += 1).or_insert(1);
    }

    let mut heap = BinaryHeap::<Frequency>::new();
    for entry in frequencies {
        let frequency: Frequency = entry.into();
        heap.push(frequency);
    }

    let a1 = heap.pop().unwrap().key;
    let a2 = heap.pop().unwrap().key;
    let a3 = heap.pop().unwrap().key;

    print!("Part 1 answer: {}", a1 * a2 * a3);
}

pub fn part2() {
    let body = read_to_string("inputs/day1.txt").unwrap();
    let lines: Vec<u64> = body
        .split('\n')
        .filter_map(|str| str.parse::<u64>().ok())
        .collect();

    let mut frequencies = HashMap::<u64, u64>::new();

    for key in lines {
        let entry = frequencies.entry(key);
        entry.and_modify(|e| *e += 1).or_insert(1);
    }

    let mut heap = BinaryHeap::<Reverse<Frequency>>::new();
    for entry in frequencies {
        let frequency: Frequency = entry.into();
        heap.push(Reverse(frequency));
    }

    let a1 = heap.pop().unwrap().0.key;
    let a2 = heap.pop().unwrap().0.key;
    let a3 = heap.pop().unwrap().0.key;

    print!("Part 2 answer: {}", a1 * a2 * a3);
}
