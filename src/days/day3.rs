use crate::utils::Point;
use std::collections::{BTreeSet, HashSet};
use std::hash::Hash;

pub fn solve(input: String) -> (usize, usize) {
    let trees = input.lines().map(|line| line.chars().enumerate()).enumerate().map(|(y, line)| line.filter(|(_, c)| *c == '#').map(move |(x, c)| Point::new(x as i32, y as i32)).collect::<HashSet<Point>>()).flatten().collect::<HashSet<Point>>();
    let part1 = solve_part1(&trees);
    let part2 = solve_part2(&trees);
    (part1, part2)
}

#[derive(Hash, Eq, PartialEq, Debug)]
struct Square {
    points: BTreeSet<Point>,
}

impl Square {
    fn new(point1: Point, point2: Point, point3: Point, point4: Point) -> Self {
        Square { points: BTreeSet::from([point1, point2, point3, point4]) }
    }
}

fn solve_part1(trees: &HashSet<Point>) -> usize {
    let mut squares: HashSet<Square> = HashSet::new();
    for tree in trees.iter() {
        for vertical in trees.iter().filter(|&other| other.get_x() == tree.get_x() && other.get_y() != tree.get_y()) {
            let side_length = vertical.get_y().abs_diff(tree.get_y()) as i32;
            if trees.contains(&Point::new(tree.get_x() + side_length, tree.get_y())) &&
                trees.contains(&Point::new(tree.get_x() + side_length, vertical.get_y())) {
                squares.insert(Square::new(
                    tree.clone(),
                    vertical.clone(),
                    Point::new(tree.get_x() + side_length, tree.get_y()),
                    Point::new(tree.get_x() + side_length, vertical.get_y()),
                ));
            }
        }
    }
    squares.len()
}

fn solve_part2(trees: &HashSet<Point>) -> usize {
    let mut squares: HashSet<Square> = HashSet::new();
    for tree1 in trees.iter() {
        for tree2 in trees.iter().filter(|tree| tree != &tree1) {
            let side = tree1.sub(tree2);
            let direction = Point::new(-1 * side.get_y(), side.get_x());
            if trees.contains(&(tree1.add(&direction))) && trees.contains(&(tree2.add(&direction))) {
                squares.insert(Square::new(
                    tree1.clone(),
                    tree2.clone(),
                    tree1.add(&direction),
                    tree2.add(&direction),
                ));
            }
            if trees.contains(&(tree1.sub(&direction))) && trees.contains(&(tree2.sub(&direction))) {
                squares.insert(Square::new(
                    tree1.clone(),
                    tree2.clone(),
                    tree1.sub(&direction),
                    tree2.sub(&direction),
                ));
            }
        }
    }
    squares.len()
} 
