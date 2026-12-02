use crate::test_println;

pub fn solve(input: String) -> (usize, usize) {
    let part1 = solve_part1(input.clone());
    let part2 = solve_part2(input.clone());
    (part1, part2)
}

fn solve_part1(input: String) -> usize {
    let waypoints = String::from("roygbv");
    let waypoints = waypoints.chars().cycle();
    let mut i = 0;
    for c in input.chars() {
        i = waypoints.clone().enumerate().skip(i + 1).find(|(_, w)| *w == c).unwrap().0;
    }
    i
}

fn sort_chars(a: &char, b: &char) -> std::cmp::Ordering {
    let order = String::from("rvbgyo");
    order.find(*a).cmp(&order.find(*b))
}

fn solve_part2(input: String) -> usize {
    let mut input: Vec<char> = input.chars().collect();
    input.sort_by(sort_chars);
    test_println!("rearranged program: {}", input.iter().collect::<String>());
    let waypoints = String::from("roygbv");
    let waypoints = waypoints.chars().cycle();
    let mut i = 0;
    for c in input {
        i = waypoints.clone().enumerate().skip(i + 1).find(|(_, w)| *w == c).unwrap().0;
    }
    i
}