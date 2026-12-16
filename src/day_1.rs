use std::collections::HashMap;
use std::fs;

pub fn solve() {
    let data = fs::read_to_string("./data/day_1.txt")
        .expect("Failed to read data.");
    let data: Vec<u32> = data.split("\n")
        .map(|x: &str| x.parse().expect("Oops"))
        .collect();

    let mut scores: HashMap<u32, u32> = HashMap::new();

    for d in data {
        match scores.get(&d) {
            Some(_) => {
                scores.entry(d).and_modify(|val| *val += 1);
            }
            None => {
                scores.insert(d, 1);
            }
        }
    };

    // Part 1 - find the most common
    let mut first: (u32, u32) = (0, 0);
    let mut second: (u32, u32) = (0, 0);
    let mut third: (u32, u32) = (0, 0);
    // Part 2 - find the least common
    let mut last: (u32, u32) = (0, 100000);
    let mut second_last: (u32, u32) = (0, 100000);
    let mut third_last: (u32, u32) = (0, 100000);

    for (k, v) in &scores {
        if v >= &first.1 {
            third = (second.0.clone(), second.1.clone());
            second = (first.0.clone(), first.1.clone());
            first = (k.clone(), v.clone());
        } else if v >= &second.1 {
            third = (second.0.clone(), second.1.clone());
            second = (k.clone(), v.clone());
        } else if v >= &third.1 {
            third = (k.clone(), v.clone());
        }

        if v <= &last.1 {
            third_last = (second_last.0.clone(), second_last.1.clone());
            second_last = (last.0.clone(), last.1.clone());
            last = (k.clone(), v.clone());
        } else if v <= &second_last.1 {
            third_last = (second_last.0.clone(), second_last.1.clone());
            second_last = (k.clone(), v.clone());
        } else if v <= &third_last.1 {
            third_last = (k.clone(), v.clone());
        }
    }

    println!("First - id: {}, number of times: {}", first.0, first.1);
    println!("Second - id: {}, number of times: {}", second.0, second.1);
    println!("Third - id: {}, number of times: {}", third.0, third.1);
    println!("Last - id: {}, number of times: {}", last.0, last.1);
    println!("Second last - id: {}, number of times: {}", second_last.0, second_last.1);
    println!("Third last - id: {}, number of times: {}", third_last.0, third_last.1);

}