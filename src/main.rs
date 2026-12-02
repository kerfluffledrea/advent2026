use std::env;
mod day1;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day_to_run: i32 = args[1].trim().parse::<i32>().unwrap();
    match day_to_run {
        1 => day1::dusty_shed(),
        _ => println!("Bad Input!"),
    }
}