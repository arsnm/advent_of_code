fn id(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn to(start: char, end: char) -> u32 {
    let (ids, ide) = (id(start), id(end));
    if ids < ide {
        ide - ids
    } else {
        6 - ids + ide
    }
}

#[aoc(day2, part1)]
fn part1(input: &str) -> u32 {
    let mut dist = 0;
    let mut start = 'r';
    for c in input.trim().chars() {
        dist += to(start, c);
        start = c;
    }
    dist
}

#[aoc(day2, part2)]
fn part2(input: &str) -> u32 {
    let input = input.trim();
    let len = input.len() as u32;

    let min_non_r = input.chars().map(id).filter(|&i| i > 0).min();

    let loss = match min_non_r {
        Some(min_id) => 6 - min_id,
        None => 0,
    };

    6 * len - loss
}
