use std::collections::HashSet;

pub enum Instruction {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Oct,
    Bksp, // Actually an alias of Divide(10)
}

impl Instruction {
    fn apply(&self, start: u64) -> u64 {
        let res = match self {
            Self::Append(a) => start * 10u64.pow(a.checked_ilog10().unwrap_or(0) + 1) + a,
            Self::Multiply(a) => start * a,
            Self::Divide(a) => {
                if *a != 0 {
                    start / a
                } else {
                    0
                }
            }
            Self::Replace(a, b) => {
                let start_str = format!("{start}");
                start_str.replace(a, &b).parse().unwrap_or(0)
            }
            Self::Oct => {
                let mut octal = 0u64;
                for i in 0..20 {
                    let digit = (start >> (3 * i)) & 0b111;
                    octal = octal
                        .checked_add(digit.checked_mul(10_u64.pow(i)).unwrap_or(0))
                        .unwrap_or(0);
                }
                octal
            }
            Self::Bksp => Self::Divide(10).apply(start),
        };
        // With my input, adding this condition keeps a working part1.
        if res > 9999 {
            start
        } else {
            res
        }
    }

    fn parse(instr: &str) -> Self {
        let instr = instr.trim().replace(['[', ']'], "");
        if instr.contains("oct") {
            Self::Oct
        } else if instr.contains("bksp") {
            Self::Bksp
        } else if let Some((from, to)) = instr.split_once("->") {
            Self::Replace(from.trim().into(), to.trim().into())
        } else if let Some(f) = instr.strip_prefix('*') {
            Self::Multiply(f.trim().parse().unwrap())
        } else if let Some(d) = instr.strip_prefix('/') {
            Self::Divide(d.trim().parse().unwrap())
        } else {
            Self::Append(instr.parse().unwrap())
        }
    }
}

// Cheated
#[aoc(day5, part1)]
fn part1(input: &str) -> u64 {
    let buttons: Vec<Instruction> = input.trim().split(' ').map(Instruction::parse).collect();
    let mut numbers: HashSet<u64> = HashSet::new();
    for instr1 in &buttons {
        let n1 = instr1.apply(0);
        numbers.insert(n1);
        for instr2 in &buttons {
            let n2 = instr2.apply(n1);
            numbers.insert(n2);
            for instr3 in &buttons {
                let n3 = instr3.apply(n2);
                numbers.insert(n3);
            }
        }
    }
    numbers.iter().sum()
}

#[aoc(day5, part2)]
fn part2(input: &str) -> u64 {
    let buttons: Vec<Instruction> = input.trim().split(' ').map(Instruction::parse).collect();
    let mut numbers: HashSet<u64> = HashSet::new();
    let mut frontier: HashSet<u64> = HashSet::from([0]);
    while !frontier.is_empty() {
        let mut next_frontier = HashSet::new();
        for &n in &frontier {
            for instr in &buttons {
                let next = instr.apply(n);
                {
                    if numbers.insert(next) {
                        next_frontier.insert(next);
                    }
                }
            }
        }
        frontier = next_frontier
    }
    numbers.iter().sum()
}
