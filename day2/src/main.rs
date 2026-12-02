use std::fs::read_to_string;

// robots color sequence
const SEQ: &str = "roygbv";

fn main() {
    // for part 2 pass the input to rearrange_to_longuest then calculate the distance
    println!(
        "{}",
        calc_distance(read_to_string("src/input.txt").unwrap())
    )
}

fn calc_distance(program: String) -> i32 {
    let seq: Vec<char> = SEQ.chars().collect();
    let length = seq.len() as i32;

    let mut distance = 0;
    let mut pos: i32 = 0;

    for c in program.trim().chars() {
        let target = seq.iter().position(|&ch| ch == c).unwrap() as i32;
        distance += pos_dist(pos, target, length);
        pos = target;
    }

    distance
}

// an always positive distance using an always positive remainder
// so the distance wont be negative if the number is behind you
fn pos_dist(pos: i32, target: i32, length: i32) -> i32 {
    (target - pos - 1).rem_euclid(length) + 1
}

#[warn(dead_code)]
// used for part 2
fn rearrange_to_longuest(program: &str) -> String {
    let mut new_prog = String::new();

    // count the color counts
    let mut counts = [0usize; 6];
    for c in program.trim().chars() {
        let idx = SEQ.find(c).unwrap();
        counts[idx] += 1;
    }

    let mut pos = 0;
    loop {
        // among colors still available, pick the one with the longest distance from our position.
        let best = (0..6)
            .filter(|&i| counts[i] > 0)
            .max_by_key(|&i| pos_dist(pos as i32, i as i32, SEQ.len() as i32));

        match best {
            Some(i) => {
                new_prog.push(SEQ.as_bytes()[i] as char);
                counts[i] -= 1;
                pos = i;
            }
            None => break,
        }
    }
    new_prog
}
