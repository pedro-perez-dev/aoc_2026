mod day_1;
mod day_2;

use std::io;

fn main() {
    println!("What day would you like to solve?");

    let mut problem: String = String::new();

    io::stdin()
        .read_line(&mut problem)
        .expect("Could not read input");

    let problem: u32 = problem.trim().parse().expect("Please type a number!");

    match problem {
        1 => day_1::solve(),
        2 => day_2::solve(),
        _ => println!("I don't have a solution for that :("),
    }
}