#[macro_use]
extern crate aoc;

pub mod register {
    include!(concat!(env!("OUT_DIR"), "/register.rs"));
}

pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;

// Copy-paste
// #[aoc(day_, part1)]
// fn part1(_input: &str) {}

// #[aoc(day_, part2)]
// fn part2(_input: &str) {}
