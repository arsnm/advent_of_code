use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[aoc(day1, part1)]
fn part1(input: &[usize]) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for &val in input {
        *counts.entry(val).or_insert(0) += 1;
    }

    let mut top3: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::with_capacity(3);

    for (value, count) in counts {
        let entry = Reverse((count, value));
        if top3.len() < 3 {
            top3.push(entry);
        } else if let Some(&smallest_top) = top3.peek() && entry < smallest_top {
            top3.pop();
            top3.push(entry);
        }
    }
    top3.iter().map(|Reverse((_, v))| v).product()
}

#[aoc(day1, part2)]
fn part2(input: &[usize]) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for &val in input {
        *counts.entry(val).or_insert(0) += 1;
    }

    let mut top3: BinaryHeap<(usize, usize)> = BinaryHeap::with_capacity(3);

    for (value, count) in counts {
        let entry = (count, value);
        if top3.len() < 3 {
            top3.push(entry);
        } else if let Some(&biggest_min) = top3.peek() && entry < biggest_min {
            top3.pop();
            top3.push(entry);
        }
    }
    top3.iter().map(|(_, v)| v).product()
}
