use std::collections::{HashMap, HashSet, VecDeque};

pub fn solve(input: String) -> (usize, usize) {
    let part1 = solve_part1(input.clone());
    let part2 = solve_part2(input.clone());
    (part1, part2)
}

#[derive(Debug)]
struct Machine {
    pub indicator_lights: Vec<bool>,
    pub buttons: Vec<Vec<u8>>,
    pub joltages: Vec<usize>,
}

impl Machine {
    fn new() -> Machine {
        Machine {
            indicator_lights: Vec::new(),
            buttons: Vec::new(),
            joltages: Vec::new(),
        }
    }

    fn press_light_button(light_state: &Vec<bool>, button: &Vec<u8>) -> Vec<bool> {
        let mut new_state = light_state.clone();
        for i in button {
            new_state[*i as usize] = !new_state[*i as usize];
        }
        new_state
    }

    fn press_joltage_button(joltage_state: &Vec<usize>, button: &Vec<u8>) -> Vec<usize> {
        let mut new_state = joltage_state.clone();
        for i in button {
            new_state[*i as usize] += 1;
        }
        new_state
    }

    fn minimal_button_presses_lights(&self) -> usize {
        let mut queue: VecDeque<(Vec<bool>, usize)> = VecDeque::new();
        queue.push_back((vec![false; self.indicator_lights.len()], 0));
        let mut seen: HashSet<Vec<bool>> = HashSet::new();
        seen.insert(vec![false; self.indicator_lights.len()]);
        while !queue.is_empty() {
            let (current_state, presses) = queue.pop_front().unwrap();
            for button in &self.buttons {
                let new_state = Machine::press_light_button(&current_state, button);
                if new_state == self.indicator_lights {
                    return presses + 1;
                }
                if !seen.contains(&new_state) {
                    queue.push_back((new_state.clone(), presses + 1));
                    seen.insert(new_state);
                }
            }
        }
        panic!("No solution found in bfs for {:?}", self);
    }

    fn minimal_button_presses_joltage(&self) -> usize {
        let mut queue: VecDeque<(Vec<usize>, usize)> = VecDeque::new();
        queue.push_back((vec![0; self.joltages.len()], 0));
        let mut seen: HashSet<Vec<usize>> = HashSet::new();
        seen.insert(vec![0; self.joltages.len()]);
        let mut solution_parts: HashMap<Vec<usize>, usize> = HashMap::new();
        while !queue.is_empty() {
            let (current_state, presses) = queue.pop_front().unwrap();
            let difference = current_state.iter().zip(self.joltages.iter()).map(|(&a, &b)| a.abs_diff(b)).collect::<Vec<usize>>();
            println!("{:?}\n", difference);
            let diff_gcd = difference.iter().fold(0, |acc, &x| gcd::binary_usize(acc, x));
            let norm_diff = difference.iter().map(|&x| x / diff_gcd).collect::<Vec<usize>>();
            if solution_parts.contains_key(&norm_diff) {
                println!("Found solution with {} presses (gcd) norm_diff: {:?} at step {}", presses + solution_parts[&norm_diff] * diff_gcd, norm_diff, presses);
                return presses + solution_parts[&norm_diff] * diff_gcd;
            }
            for button in &self.buttons {
                let new_state = Machine::press_joltage_button(&current_state, button);
                if new_state == self.joltages {
                    //println!("Found solution with {} presses (normal)", presses + 1);
                    return presses + 1;
                }
                if new_state > self.joltages {
                    continue;
                }
                if !seen.contains(&new_state) {
                    queue.push_back((new_state.clone(), presses + 1));
                    seen.insert(new_state.clone());
                    solution_parts.insert(new_state, presses + 1);
                }
            }
        }
        panic!("No solution found in bfs for {:?}", self);
    }
}

fn parse_input(input: String) -> Vec<Machine> {
    let mut machines: Vec<Machine> = Vec::new();
    for line in input.lines() {
        let mut machine: Machine = Machine::new();
        for str in line.split_whitespace() {
            if str.starts_with('[') {
                for c in str.chars() {
                    match c {
                        '.' => machine.indicator_lights.push(false),
                        '#' => machine.indicator_lights.push(true),
                        _ => { if c != '[' && c != ']' { println!("indicator lights contained character '{}'", c) } }
                    }
                }
            }
            if str.starts_with('(') {
                let mut button: Vec<u8> = Vec::new();
                for c in str.chars() {
                    if c.is_digit(10) {
                        button.push(c.to_digit(10).unwrap() as u8);
                    }
                }
                machine.buttons.push(button);
            }
            if str.starts_with('{') {
                for num in str.split(|c: char| !c.is_numeric()) {
                    if let Ok(num) = num.parse::<usize>() {
                        machine.joltages.push(num);
                    }
                }
            }
        }
        machines.push(machine);
    }
    machines
}

fn solve_part1(input: String) -> usize {
    let machines = parse_input(input);
    machines.iter().fold(0, |acc, machine| {
        acc + machine.minimal_button_presses_lights()
    })
}

fn solve_part2(input: String) -> usize {
    let machines = parse_input(input);
    machines.iter().fold(0, |acc, machine| {
        acc + machine.minimal_button_presses_joltage()
    })
} 
