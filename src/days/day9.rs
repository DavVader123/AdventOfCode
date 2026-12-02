use crate::test_println;

pub fn solve(input: String) -> (usize, usize) {
    let coords: Vec<Point> = input
        .lines()
        .map(|l| l.split_once(',').unwrap())
        .map(|pair| Point { x: pair.0.parse().unwrap(), y: pair.1.parse().unwrap() })
        .collect();
    let part1 = solve_part1(coords.clone());
    let part2 = solve_part2(coords.clone());
    (part1, part2)
}

#[derive(Debug, Clone)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn new(x: usize, y: usize) -> Point {
        Point { x, y }
    }
    pub fn area(a: &Point, b: &Point) -> usize {
        (a.x.abs_diff(b.x) + 1) * (a.y.abs_diff(b.y) + 1)
    }
}

fn solve_part1(coords: Vec<Point>) -> usize {
    let mut max_size = 0;
    for a in coords.iter() {
        for b in coords.iter() {
            let size = Point::area(a, b);
            if size > max_size {
                max_size = size;
            }
        }
    }
    max_size
}

#[inline]
fn between<T: PartialOrd>(x: T, a: T, b: T) -> bool {
    a < x && x < b || a > x && x > b
}

fn solve_part2(coords: Vec<Point>) -> usize {
    let mut edges: Vec<(Point, Point)> = Vec::new();
    for i in 0..coords.len() {
        edges.push((coords[i].clone(), coords[if i == coords.len() - 1 { 0 } else { i + 1 }].clone()));
    }
    let mut max_size = 0;
    let mut rectangle: (Point, Point) = (Point::new(0, 0), Point::new(0, 0));
    for a in coords.iter() {
        for b in coords.iter() {
            let min_x = a.x.min(b.x);
            let max_x = a.x.max(b.x);
            let min_y = a.y.min(b.y);
            let max_y = a.y.max(b.y);
            let mut allowed = true;
            for edge in edges.iter() {
                if  {
                    test_println!("{:?} disallows {:?} x {:?}", edge, a, b);
                    allowed = false;
                    break;
                }
                if (a.y == edge.0.y && b.y == edge.1.y || a.y == edge.1.y && b.y == edge.0.y) && edge.0.x != a.x && edge.0.x != b.x {
                    test_println!("{:?} disallows {:?} x {:?}", edge, a, b);
                    allowed = false;
                    break;
                }
                if (between(edge.0.x, a.x, b.x)) && (between(edge.0.y, a.y, b.y)) {
                    test_println!("{:?} disallows {:?} x {:?} (point is completely within)", edge.0, a, b);
                    allowed = false;
                    break;
                }
                if (between(edge.1.x, a.x, b.x)) && (between(edge.1.y, a.y, b.y)) {
                    test_println!("{:?} disallows {:?} x {:?} (point is completely within)", edge.1, a, b);
                    allowed = false;
                    break;
                }
            }
            if allowed {
                let size = Point::area(a, b);
                if size > max_size {
                    rectangle = (a.clone(), b.clone());
                    max_size = size;
                }
            }
        }
    }
    test_println!("Rectangle: {:?} x {:?}", rectangle.0, rectangle.1);
    max_size
}
