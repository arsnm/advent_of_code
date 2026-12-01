use std::str::FromStr;

#[aoc(day1, part1)]
fn part1(input: &str) -> u64 {
    let mut total_mass: u64 = 0;

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let raw_mass = u64::from_str(trimmed).unwrap();
        let computed_mass = (raw_mass / 3).saturating_sub(2);
        total_mass += computed_mass;
    }

    total_mass
}

#[aoc(day1, part2)]
fn part2(input: &str) -> u64 {
    let mut total_mass = 0u64;

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let raw_mass = u64::from_str(trimmed).unwrap();
        let mut computed_mass = raw_mass;
        while computed_mass > 0 {
            computed_mass = (computed_mass / 3).saturating_sub(2);
            total_mass += computed_mass;
        }
    }

    total_mass
}
