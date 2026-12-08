fn parse<'a>(input: &[&'a str]) -> (&'a str, usize, usize) {
    (
        input[0].trim().strip_prefix("Seed: ").unwrap(),
        input[1]
            .trim()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap(),
        input[2]
            .trim()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap(),
    )
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    let end = start - 1 + length;
    let mut password = seed.as_bytes().to_vec();

    let mut len = password.len();
    let mut max_count = 0usize;
    while len < end {
        len += max_count + 1;
        max_count += 1;
    }

    let needed_prefix = (2 * max_count).min(end);
    let mut count = 0usize;
    while password.len() < needed_prefix {
        for i in (count..2 * count + 1).rev() {
            password.push(password[i]);
        }
        count += 1;
    }

    let mut pos = seed.len() + count * (count + 1) / 2;
    let mut result = Vec::with_capacity(length);
    while pos < end {
        let step_len = count + 1;
        let step_end = pos + step_len;
        if step_end > start - 1 {
            let skip = (start - 1).saturating_sub(pos);
            let take = (end.min(step_end)) - (pos + skip);
            let slice = &password[count..2 * count + 1];
            result.extend(slice.iter().rev().skip(skip).take(take).copied());
        }
        pos = step_end;
        count += 1
    }
    String::from_utf8(result).unwrap()
}

#[aoc(day8, part1)]
fn part1(input: &[&str]) -> String {
    let (seed, start, length) = parse(input);
    solve(seed, start, length)
}

#[aoc(day8, part2)]
fn part2(input: &[&str]) -> String {
    let (seed, mut start, length) = parse(input);
    start += 100000000000000;
    solve(seed, start, length)
}
