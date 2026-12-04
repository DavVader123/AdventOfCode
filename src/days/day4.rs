use crate::test_println;
use std::cmp::max;

pub fn solve(input: String) -> (usize, usize) {
    let part1 = solve_part1(input.clone());
    let part2 = solve_part2(input.clone());
    (part1, part2)
}

fn least_instructions(barcode: Vec<char>) -> usize {
    let colors = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut min = max(colors.iter().filter(|c| barcode.contains(*c)).count(), 1);
    let mut instruction: Vec<&char> = Vec::new();
    while min < barcode.len() {
        let mut works = true;
        let mut seq = barcode.iter();
        instruction = seq.by_ref().take(min).collect::<Vec<&char>>();
        test_println!("instruction: {:?} at size {}", instruction, min);
        loop {
            let chunk = seq.by_ref().take(min).collect::<Vec<&char>>();
            test_println!("chunk: {:?}", chunk);
            if chunk.is_empty() {
                break;
            }
            for i in 0..chunk.len() {
                if *instruction[i] != '?' && *chunk[i] != '?' && *chunk[i] != *instruction[i] {
                    works = false;
                    break;
                }
                if *instruction[i] == '?' && *chunk[i] != '?' {
                    instruction[i] = chunk[i];
                }
            }
            if !works {
                break;
            }
        }
        if works {
            break;
        }
        min += 1;
    }
    test_println!("barcode: {:?} needs {} instructions namely: {}\n", barcode, min, instruction.into_iter().collect::<String>());
    min
}

fn solve_part1(input: String) -> usize {
    input.lines().fold(0, |sum, barcode| {
        let barcode = barcode.chars().collect::<Vec<char>>();
        let min = least_instructions(barcode);
        sum + min
    })
}

fn solve_part2(input: String) -> usize {
    let long_barcode = input.lines().map(|line| line.chars().collect::<Vec<char>>()).flatten().collect::<Vec<char>>();
    least_instructions(long_barcode)
} 
