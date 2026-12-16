use std::collections::HashMap;
use std::fs;

pub fn solve() {

    let data = fs::read_to_string("./data/day_2.txt")
        .expect("Failed to read data");

    println!("===== Part 1 =====");
    part_1(&data);

    println!("===== Part 2 =====");
    part_2(&data);
}

fn part_1(data: &String) {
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

fn part_2(data: &String) {
    /*
    1. Create a hashmap of char => times it appears
    2. Use the hashmap to generate the reordered string (by finding the furthest waypoints each time)
    3. Create the reordered string, starting at 'r'
    */
    // 1.
    let mut hash: HashMap<char, u32> = HashMap::new();

    for c in data.chars() {
        if let Some(count) = hash.get_mut(&c) {
            *count += 1;
        } else {
            hash.insert(c, 1);
        }
    }
    // 2.
    let mut reordered = String::from("");
    let mut curr_waypoint = 'r';
    while hash.keys().len() > 0 {
        // Add the curr_waypoint N times, remove it from the hashmap, update curr_waypoint to the furthest
        let waypoint_steps = hash.get(&curr_waypoint).copied().unwrap_or(0);
        for i in 0..waypoint_steps {
            reordered.push(curr_waypoint);
        }
        hash.remove(&curr_waypoint);
        let remaining: Vec<_> = hash.keys().cloned().collect();
        curr_waypoint = get_furthest_waypoint(curr_waypoint, remaining);
    }
    // 3.
    part_1(&reordered);
}

fn get_furthest_waypoint(current: char, remaining: Vec<char>) -> char {
    let mut max = current.clone();
    let mut max_distance = 0;
    for c in remaining {
        let diff = get_steps_between(current, c);
        if diff > max_distance {
            max = c;
            max_distance = diff;
        }
    }
    max
}

fn get_steps_between(start_pos: char, end_pos: char) -> i8 {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];

    let start_pos_idx: i8 = match order.iter().position(|x| x == &start_pos) {
        Some(i) => i as i8,
        _ => panic!("Invalid start position character: {start_pos}"),
    };
    let end_pos_idx: i8 = match order.iter().position(|x| x == &end_pos) {
        Some(i) => i as i8,
        _ => panic!("Invalid end position character: {end_pos}"),
    };
    let diff = &end_pos_idx - &start_pos_idx;
    let full_round = order.len() as i8;
    if diff == 0 {full_round} else { if diff > 0 { diff } else {diff + full_round} }

}