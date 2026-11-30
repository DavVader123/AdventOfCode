use crate::days::day8_structs::{BoxPair, Circuit, JunctionBox};
use crate::test_println;
use std::collections::BinaryHeap;

pub fn solve(input: String) -> (usize, usize) {
    let boxes: Vec<JunctionBox> = input
        .lines()
        .map(|line| {
            let split: Vec<usize> = line.split(",").map(|s| s.parse::<usize>().unwrap()).collect();
            JunctionBox::new(split[0], split[1], split[2])
        })
        .collect();
    let (mut part1, mut part2) = (0, 0);
    let mut pairs: BinaryHeap<BoxPair> = BinaryHeap::new();
    for i in 0..boxes.len() {
        for j in i + 1..boxes.len() {
            pairs.push(BoxPair::new(boxes[i], boxes[j]));
        }
    }
    let mut i = 1;
    let mut circuits: Vec<Circuit> = boxes.into_iter().map(|box_| Circuit::from(box_)).collect();
    while let Some(pair) = pairs.pop() {
        circuits.push(Circuit::from(pair));
        merge_circuits(&mut circuits);
        if i == if cfg!(feature = "test_run") { 10 } else { 1000 } {
            circuits.sort();
            part1 = circuits.iter().take(3).map(|c| c.size()).product();
            println!("part 1 done!");
        }
        if circuits.len() == 1 {
            part2 = pair.mult_x_coords();
            test_println!("{:?}", pair);
            break;
        }
        i += 1;
    }
    (part1, part2)
}

fn merge_circuits(circuits: &mut Vec<Circuit>) {
    for i in 0..circuits.len() {
        let mut j = i + 1;
        while j < circuits.len() {
            if circuits[i].overlaps(&circuits[j]) {
                let other = circuits.swap_remove(j);
                circuits[i].merge(other);
                j = i + 1;
            } else {
                j += 1;
            }
        }
    }
}
