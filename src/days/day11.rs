use crate::test_println;
use std::collections::{HashMap, VecDeque};

pub fn solve(input: String) -> (usize, usize) {
    let mut devices: HashMap<String, Vec<String>> = HashMap::new();
    for line in input.lines() {
        let (name, outputs) = line.split_once(":").unwrap();
        let outputs: Vec<String> = outputs.split(" ").map(|s| s.to_string()).filter(|s| !s.is_empty()).collect();
        devices.insert(name.to_string(), outputs);
    }
    let part1 = solve_part1(devices.clone());
    let part2 = solve_part2(devices.clone());
    (part1, part2)
}

fn get_paths(start: &str, goal: &str, devices: &HashMap<String, Vec<String>>) -> usize {
    test_println!("Finding path from {} to {}", start, goal);
    let mut queue: VecDeque<(&str, bool)> = VecDeque::new();
    queue.push_back((start, false));
    let mut paths: HashMap<&str, usize> = HashMap::new();
    paths.insert(goal, 1);
    while let Some((device, visited)) = queue.pop_front() {
        test_println!("Device: {}", device);
        if paths.contains_key(&device) {
            continue;
        }
        if !visited {
            queue.push_front((device, true));
            if let Some(outputs) = devices.get(device) {
                for output in outputs {
                    if !paths.contains_key(output.as_str()) {
                        queue.push_front((output, false));
                    }
                }
            }
        } else {
            let new_paths = devices
                .get(device)
                .map(|outputs| {
                    outputs.iter()
                        .map(|output| paths[output.as_str()])
                        .sum()
                })
                .unwrap_or(0);

            paths.insert(device, new_paths);
        }
    }
    paths[start]
}

fn solve_part1(devices: HashMap<String, Vec<String>>) -> usize {
    get_paths("you", "out", &devices)
}

fn solve_part2(devices: HashMap<String, Vec<String>>) -> usize {
    let svr_dac = get_paths("svr", "dac", &devices);
    let dac_fft = get_paths("dac", "fft", &devices);
    let fft_out = get_paths("fft", "out", &devices);
    let svr_fft = get_paths("svr", "fft", &devices);
    let fft_dac = get_paths("fft", "dac", &devices);
    let dac_out = get_paths("dac", "out", &devices);
    println!("svr_dac: {}", svr_dac);
    println!("dac_fft: {}", dac_fft);
    println!("fft_out: {}", fft_out);
    println!("svr_fft: {}", svr_fft);
    println!("fft_dac: {}", fft_dac);
    println!("dac_out: {}", dac_out);
    svr_dac * dac_fft * fft_out + svr_fft * fft_dac * dac_out
} 
