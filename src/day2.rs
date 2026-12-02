use std::collections::HashMap;
use std::{fs, println};

pub fn fulminating_farmland() {
    println!("--- Day 2: Fulminating Farmland ---");
    let program: String = fs::read_to_string("src/inputs/day2.txt").unwrap();
    println!("{}", start_robot(&program));
    
    println!("--- Pt. 2 ---");
    // get counts of each value, then order them
    let mut char_counts = HashMap::new();
    for c in program.chars() {
        char_counts.entry(c).and_modify(|a| *a += 1).or_insert(1);
    };
    
    // most travel : r v b g y o 
    let new_program = String::from(
        'r'.to_string().repeat(char_counts[&'r']) +
        &'v'.to_string().repeat(char_counts[&'v']) +
        &'b'.to_string().repeat(char_counts[&'b']) +
        &'g'.to_string().repeat(char_counts[&'g']) +
        // &'y'.to_string().repeat(char_counts[&'y']) + you sneaky fucks :> 
        &'o'.to_string().repeat(char_counts[&'o']));
    println!("{}", start_robot(&new_program));
}

fn start_robot(program : &String) -> u32 {
    let values: HashMap<char, u32> = HashMap::from([
        ('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6),
    ]);

    let mut previous_value : u32 =  1; // start on red
    let mut distance_travelled : u32 = 0;
    for waypoint in program.chars(){
        if values[&waypoint] == previous_value {
            distance_travelled += 6; 
        } else if values[&waypoint] < previous_value {
            distance_travelled += 6 - previous_value + values[&waypoint];
        } else {
            distance_travelled += values[&waypoint] - previous_value
        }
        previous_value = values[&waypoint];
    }
    return(distance_travelled);
}