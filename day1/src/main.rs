use std::cmp::Reverse;
use std::{collections::HashMap, fs::read_to_string};
fn main() {
    let input: String = read_to_string("src/input.txt").unwrap();
    let mut ocur: HashMap<&str, u32> = HashMap::new();

    for line in input.lines() {
        *ocur.entry(line).or_insert(1) += 1;
    }
    let mut sorted: Vec<_> = ocur.iter().collect();

    // for part 2 just remove the reverse
    sorted.sort_by_key(|(_, i)| Reverse(*i));

    let mut mult = 1;

    for i in 0..3 {
        mult *= sorted[i].0.parse::<i32>().unwrap();
    }

    println!("{}", mult)
}
