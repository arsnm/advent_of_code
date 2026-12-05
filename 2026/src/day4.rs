fn next(mut str: String, max_len: usize) -> Option<String> {
    match str.pop() {
        None => Some(String::from('r')),
        Some(letter) => {
            match letter {
                'r' => str.push('o'),
                'o' => str.push('y'),
                'y' => str.push('g'),
                'g' => str.push('b'),
                'b' => str.push('v'),
                'v' => {
                    if str.is_empty() {
                        if max_len < 2 {
                            return None;
                        }
                        str.push_str("rr");
                    } else {
                        str = next(str, max_len - 1)?;
                        str.push('r');
                    }
                }
                _ => unreachable!(),
            }
            Some(str)
        }
    }
}

fn pattern_matches(pattern: &str, barcode: &str) -> bool {
    let mut res = true;
    for i in 0..barcode.len() {
        if let Some(c1) = barcode.chars().nth(i)
            && let Some(c2) = pattern.chars().nth(i % pattern.len())
        {
            res = res && (c1 == '?' || c1 == c2);
        }
    }
    res
}

// Really, REALLY naive, cause every faster thing I thought about had a flaw.
#[aoc(day4, part1)]
fn part1(input: &[&str]) -> usize {
    let mut count = 0;
    for &barcode in input {
        let mut pattern = String::from("");
        while let Some(next_p) = next(pattern, barcode.len()) {
            pattern = next_p;
            if pattern_matches(&pattern, barcode) {
                count += pattern.len();
                break;
            }
        }
    }
    count
}

// This just becomes AWFUL, an O(6 ^ N) algo when N becomes big !
// N >> 4041, a.k.a WAY more operations than the number of atome in the universe, lets stop the
// carnage here and think...
// #[aoc(day4, part2)]
fn _part2(barcode: &str) -> usize {
    let clean_barcode = String::from(barcode).replace('\n', "");
    let mut pattern = String::from("");
    while let Some(next_p) = next(pattern, clean_barcode.len()) {
        pattern = next_p;
        if pattern_matches(&pattern, &clean_barcode) {
            return pattern.len();
        }
    }
    unreachable!()
}

// O(N ^ 2) !!!! This took me a full hour to find (!!) when, with hindsight, its not even that
// complicated..... I even explored the route of graphs and automata...
#[aoc(day4, part2)]
fn part2_faster(barcode: &str) -> usize {
    let cleaned = String::from(barcode).replace('\n', "");
    let barcode = cleaned.as_bytes();
    'outer: for pattern_len in 1..barcode.len() {
        let mut to_match = vec![b'?'; pattern_len];
        for i in 0..barcode.len() {
            if barcode[i] == b'?' {
                continue;
            }
            if to_match[i % pattern_len] == b'?' {
                to_match[i % pattern_len] = barcode[i];
            } else if to_match[i % pattern_len] != barcode[i] {
                continue 'outer;
            }
        }
        return pattern_len;
    }
    unreachable!()
}

#[aoc(day4, part1, faster)]
fn part1_faster(input: &[&[u8]]) -> usize {
    let mut count = 0;
    for &barcode in input {
        'outer: for pattern_len in 1..=barcode.len() {
            let mut to_match = vec![b'?'; pattern_len];
            for i in 0..barcode.len() {
                if barcode[i] == b'?' {
                    continue;
                }
                if to_match[i % pattern_len] == b'?' {
                    to_match[i % pattern_len] = barcode[i];
                } else if to_match[i % pattern_len] != barcode[i] {
                    continue 'outer;
                }
            }
            count += pattern_len;
            break;
        }
    }
    count
}
