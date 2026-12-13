use std::collections::HashMap;

#[derive(Debug)]
enum Position<'a> {
    At(i32, i32),
    From(i32, i32, &'a str),
    InBetween(&'a str, &'a str),
}

fn parse_coords(s: &str) -> Option<(i32, i32)> {
    let (x, y) = s.trim().split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

fn parse<'a>(input: &[&'a str]) -> HashMap<&'a str, Position<'a>> {
    let mut entries = HashMap::new();

    for &line in input {
        let Some((id, rest)) = line.split_once(" is ") else {
            continue;
        };

        if let Some(coords) = rest.strip_prefix("at ")
            && let Some((x, y)) = parse_coords(coords)
        {
            entries.insert(id, Position::At(x, y));
        } else if let Some(between) = rest.strip_prefix("between ")
            && let Some((a, b)) = between.split_once(" and ")
        {
            entries.insert(
                id,
                Position::InBetween(a.trim(), b.trim()),
            );
        } else if let Some((coords, target)) = rest.split_once(" from ")
            && let Some((x, y)) = parse_coords(coords)
        {
            entries.insert(id, Position::From(x, y, target.trim()));
        }
    }

    entries
}

fn extend_relations<'a>(positions: HashMap<&'a str, Position<'a>>) -> HashMap<&'a str, Vec<Position<'a>>> {
    let mut extended = HashMap::new();
    for (id, pos) in positions {
        match pos {
            Position::From(off_x, off_y, a ) => extended.insert()
        }
        extended.insert(id, vec![pos]);
    }

    let

    extended
}

fn resolve_dependencies<'a>(of: &'a str, from: Option<&'a str>, positions: &HashMap<&'a str, Position>) -> (i32, i32) {
    println!("We want {of}");
    match positions.get(of) {
        None => unreachable!(),
        Some(Position::At(x, y)) => (*x, *y),
        Some(Position::From(off_x, off_y, a)) => {
            let (x_a, y_a) = resolve_dependencies(a, Some(of), &positions);
            (x_a + off_x, y_a + off_y)
        }
        Some(Position::InBetween(a, b)) => {
            let (x_a, y_a) = resolve_dependencies(a, of, &positions);
            let (x_b, y_b) = resolve_dependencies(b, of, &positions);
            ((x_a + x_b) / 2, (y_a + y_b) / 2)
        }
    }
}

#[aoc(day7, part1)]
fn part1(input: &[&str]) -> String {
    let positions = parse(input);
    let (shovel_x, shovel_y) = resolve_dependencies("SHOVEL", &positions);
    format!("{shovel_x},{shovel_y}")
}

#[aoc(day7, part2)]
fn part2(input: &[&str]) -> String {
    let positions = extend_relations(parse(input));
    let (giantx_x, giantx_y) = resolve_dependencies("X", &positions);
    format!("{giantx_x},{giantx_y}")
}
