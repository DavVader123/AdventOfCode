pub fn solve(input: String) -> (usize, usize) {
    let coords: Vec<(usize, usize)> = input
        .lines()
        .map(|l| l.split_once(',').unwrap())
        .map(|pair| (pair.0.parse().unwrap(), pair.1.parse().unwrap()))
        .collect();
    let part1 = solve_part1(coords.clone());
    let part2 = solve_part2(coords.clone());
    (part1, part2)
}

fn solve_part1(input: Vec<(usize, usize)>) -> usize {
    let mut max_size = 0;
    for a in input.iter() {
        for b in input.iter() {
            let size = (a.0.abs_diff(b.0) + 1) * (a.1.abs_diff(b.1) + 1);
            if size > max_size {
                max_size = size;
            }
        }
    }
    max_size
}

fn solve_part2(input: Vec<(usize, usize)>) -> usize {
    0
}
