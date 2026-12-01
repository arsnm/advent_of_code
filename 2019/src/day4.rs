fn two_adjacent(n: u32) -> bool {
    if n < 10 {
        false
    } else if n < 100 {
        n / 10 == n % 10
    } else {
        let next_n = n / 10;
        next_n % 10 == n % 10 || two_adjacent(next_n)
    }
}

fn adjacence_rule(mut n: u32) -> bool {
    let mut prev = n % 10;
    let mut grp_len = 1;
    n /= 10;

    while n > 0 {
        let digit = n % 10;
        if digit == prev {
            grp_len += 1;
        } else {
            if grp_len == 2 {
                return true;
            }
            prev = digit;
            grp_len = 1;
        }
        n /= 10;
    }
    grp_len == 2
}

fn never_increase_rl(mut n: u32) -> bool {
    let mut res = true;
    while n > 10 {
        let next_n = n / 10;
        res = res && next_n % 10 <= n % 10;
        n = next_n;
    }
    res
}

#[aoc(day4, part1)]
fn part1(input: &str) -> u32 {
    let (lb, ub) = input.trim().split_once('-').unwrap();
    let (lb, ub): (u32, u32) = (lb.parse().unwrap(), ub.parse().unwrap());
    let mut count = 0;
    for i in lb..=ub {
        if two_adjacent(i) && never_increase_rl(i) {
            count += 1;
        }
    }
    count
}

#[aoc(day4, part2)]
fn part2(input: &str) -> u32 {
    let (lb, ub) = input.trim().split_once('-').unwrap();
    let (lb, ub): (u32, u32) = (lb.parse().unwrap(), ub.parse().unwrap());
    let mut count = 0;
    for i in lb..=ub {
        if adjacence_rule(i) && never_increase_rl(i) {
            count += 1;
        }
    }
    count
}
