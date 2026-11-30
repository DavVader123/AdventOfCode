use crate::test_println;
use good_lp::{Expression, ProblemVariables, Solution, SolverModel, Variable, microlp, variable};
use std::collections::{HashSet, VecDeque};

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
        test_println!("starting optimization for machine {:?}", self);
        let mut vars = ProblemVariables::new();
        let vars_vector: Vec<Variable> = self.buttons
            .iter()
            .map(|_| vars.add(variable().integer().min(0)))
            .collect();
        let objective: Expression = vars_vector.iter().copied().sum();
        let mut model = vars.minimise(objective).using(microlp);
        let mut constraints = vec![Expression::from(0); self.joltages.len()];
        for (j, button) in self.buttons.iter().enumerate() {
            for &i in button {
                constraints[i as usize] += vars_vector[j];
            }
        }
        for (expr, target) in constraints.into_iter().zip(self.joltages.clone()) {
            model = model.with(expr.eq(target as u32));
        }

        let solution = model.solve().unwrap();
        let total = vars_vector.iter().map(|&var| {
            test_println!("solution: {}", solution.value(var));
            solution.value(var) as usize
        }).sum();
        test_println!("Found total: {}\n", total);
        total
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
                        _ => {
                            if c != '[' && c != ']' {
                                println!("indicator lights contained character '{}'", c)
                            }
                        }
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
    machines.iter().fold(0, |acc, machine| acc + machine.minimal_button_presses_lights())
}

fn solve_part2(input: String) -> usize {
    let machines = parse_input(input);
    machines.iter().fold(0, |acc, machine| acc + machine.minimal_button_presses_joltage())
}
