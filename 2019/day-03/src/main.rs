use std::{
    collections::{HashMap, HashSet},
    fs,
    str::FromStr,
    vec::Vec,
};

fn get_contents() -> String {
    let input_path = "./input";
    fs::read_to_string(input_path).unwrap()
}

pub struct Mov {
    dx: i64,
    dy: i64,
    dist: i64,
}

impl Mov {
    fn new(raw: &str) -> Self {
        let (dx, dy) = match raw.chars().nth(0).unwrap() {
            'U' => (0, 1),
            'D' => (0, -1),
            'L' => (-1, 0),
            'R' => (1, 0),
            _ => panic!("Error in input."),
        };

        let dist = i64::from_str(&raw[1..]).unwrap();

        Self { dx, dy, dist }
    }
}

#[derive(Eq, Hash, PartialEq)]
pub struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn dist(&self) -> i64 {
        self.x.abs() + self.y.abs()
    }
}

fn lvl_1() -> u64 {
    let contents = get_contents();
    let wires: Vec<&str> = contents.split('\n').filter(|l| !l.is_empty()).collect();
    let wire1: Vec<Mov> = wires[0].split(',').map(|m| Mov::new(m)).collect();
    let wire2: Vec<Mov> = wires[1].split(',').map(|m| Mov::new(m)).collect();

    let mut visited_points: HashSet<Point> = HashSet::new();
    let mut current = Point { x: 0, y: 0 };
    for mv in wire1 {
        for step in 1..=mv.dist {
            visited_points.insert(Point {
                x: current.x + mv.dx * step,
                y: current.y + mv.dy * step,
            });
        }
        current.x += mv.dx * mv.dist;
        current.y += mv.dy * mv.dist;
    }

    let mut intersections: Vec<Point> = vec![];
    current = Point { x: 0, y: 0 };
    for mv in wire2 {
        for step in 1..=mv.dist {
            let p = Point {
                x: current.x + mv.dx * step,
                y: current.y + mv.dy * step,
            };
            if visited_points.contains(&p) {
                intersections.push(p);
            }
        }
        current.x += mv.dx * mv.dist;
        current.y += mv.dy * mv.dist;
    }

    let _ = intersections.sort_by_key(|p| p.dist());
    intersections[0].dist() as u64
}

fn lvl_2() -> u64 {
    let contents = get_contents();
    let wires: Vec<&str> = contents.split('\n').filter(|l| !l.is_empty()).collect();
    let wire1: Vec<Mov> = wires[0].split(',').map(|m| Mov::new(m)).collect();
    let wire2: Vec<Mov> = wires[1].split(',').map(|m| Mov::new(m)).collect();

    let mut visited_points: HashMap<Point, i64> = HashMap::new();
    let mut steps = 0;
    let mut current = Point { x: 0, y: 0 };
    for mv in wire1 {
        for step in 1..=mv.dist {
            let p = Point {
                x: current.x + mv.dx * step,
                y: current.y + mv.dy * step,
            };

            if !visited_points.contains_key(&p) {
                visited_points.insert(p, steps + step);
            }
        }
        current.x += mv.dx * mv.dist;
        current.y += mv.dy * mv.dist;
        steps += mv.dist;
    }

    let mut intersections_steps: Vec<i64> = vec![];
    current = Point { x: 0, y: 0 };
    steps = 0;
    for mv in wire2 {
        for step in 1..=mv.dist {
            let p = Point {
                x: current.x + mv.dx * step,
                y: current.y + mv.dy * step,
            };
            if let Some(steps_w1) = visited_points.get(&p) {
                intersections_steps.push(steps_w1 + steps + step);
            }
        }
        current.x += mv.dx * mv.dist;
        current.y += mv.dy * mv.dist;
        steps += mv.dist;
    }

    let _ = intersections_steps.sort();
    intersections_steps[0] as u64
}

fn main() {
    println!("day-02:1 - Result: {}", lvl_1());
    println!("day-02:2 - Result: {}", lvl_2());
}
