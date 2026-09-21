use std::fs;
use std::str::FromStr;
use std::string::String;

fn get_contents() -> String {
    let input_path = "./input";
    fs::read_to_string(input_path).unwrap()
}

fn lvl_1() -> u64 {
    let contents = get_contents();

    let mut total_mass: u64 = 0;

    for line in contents.lines() {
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

fn lvl_2() -> u64 {
    let contents = get_contents();

    let mut total_mass = 0u64;

    for line in contents.lines() {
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

fn main() {
    println!("day-01:1 - Result: {}", lvl_1());
    println!("day-01:2 - Result: {}", lvl_2());
}
