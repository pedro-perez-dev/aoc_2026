use std::fs;
pub fn solve() {
    let start = 'g';
    let end = 'r';
    println!("Steps between {start} and {end} is {}", get_steps_between(start, end));
    let data = fs::read_to_string("./data/day_2.txt")
        .expect("Failed to read data");

    let mut distance: i32 = 0;
    let mut steps: u32 = 0;
    let mut curr_waypoint = 'r';
    for c in data.chars() {
        distance += get_steps_between(curr_waypoint, c) as i32;
        curr_waypoint = c;
        steps += 1;
    }
    println!("Travelled a distance of {distance} over {steps} steps!");


}

fn get_steps_between(start_pos: char, end_pos: char) -> i8 {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];

    if order.contains(&start_pos) && order.contains(&end_pos) {
        let start_pos_idx: i8 = match order.iter().position(|x| x == &start_pos) {
            Some(i) => i as i8,
            _ => panic!("Invalid start position character"),
        };
        let end_pos_idx: i8 = match order.iter().position(|x| x == &end_pos) {
            Some(i) => i as i8,
            _ => panic!("Invalid end position character"),
        };
        let diff = &end_pos_idx - &start_pos_idx;
        let full_round = order.len() as i8;
        if diff == 0 {full_round} else { if diff > 0 { diff } else {diff + full_round} }

    } else {
        panic!("Invalid start/end positions");
    }
}