use std::collections::HashMap;
use crate::test_println;

pub fn solve(input: String) -> (usize, usize) {
    let mut ids: HashMap<usize,usize> = HashMap::new();
    for line in input.lines() {
        let id = line.parse::<usize>().expect(format!("couldn't parse line '{}'", line).as_str());
        if ids.contains_key(&id) {
            *ids.get_mut(&id).unwrap() += 1;
        } else {
            ids.insert(id.clone(), 1);
        }
    }
    let mut ids: Vec<(usize,usize)> = ids.into_iter().collect();

    ids.sort_by(|(id1, count1), (id2, count2)| count1.cmp(count2).reverse());
    test_println!("sorted ids: {:?}", ids);
    let part1 = ids.iter().take(3).map(|(id, count)| id).product();

    ids.sort_by(|(id1, count1), (id2, count2)| count1.cmp(count2));
    test_println!("sorted ids: {:?}", ids);
    let part2 = ids.iter().take(3).map(|(id, count)| id).product();
    (part1, part2)
}
