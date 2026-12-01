use std::str::FromStr;
use std::vec::Vec;

#[aoc(day2, part1)]
fn part1(input: &str) -> u64 {
    let mut code: Vec<u64> = input
        .trim()
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| u64::from_str(s).unwrap())
        .collect();

    if code[0] == 99 {
        99
    } else {
        code[1] = 12;
        code[2] = 2;
        let mut i = 0usize;
        while i + 3 < code.len() {
            let [op, i1, i2, o] = code[i..=i + 3] else {
                unreachable!()
            };
            match op {
                99 => break,
                1 => code[o as usize] = code[i1 as usize] + code[i2 as usize],
                2 => code[o as usize] = code[i1 as usize] * code[i2 as usize],
                _ => panic!("Invalid opcode."),
            }
            i += 4;
        }

        code[0]
    }
}

#[aoc(day2, part2)]
fn part2(input: &str) -> u64 {
    let code: Vec<u64> = input
        .trim()
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| u64::from_str(s).unwrap())
        .collect();

    if code[0] == 99 {
        100 * code[1] + code[2]
    } else {
        let mut memory = code.clone();
        for noun in 0..100 {
            for verb in 0..100 {
                memory[1] = noun;
                memory[2] = verb;
                let mut i = 0usize;
                while i + 3 < code.len() {
                    let [op, i1, i2, o] = code[i..=i + 3] else {
                        panic!("idk.")
                    };
                    match op {
                        99 => break,
                        1 => memory[o as usize] = memory[i1 as usize] + memory[i2 as usize],
                        2 => memory[o as usize] = memory[i1 as usize] * memory[i2 as usize],
                        _ => panic!("Invalid opcode."),
                    }
                    i += 4;
                }
                if memory[0] == 19690720 {
                    return 100 * noun + verb;
                }
            }
        }
        panic!("Error, solution not found.")
    }
}
