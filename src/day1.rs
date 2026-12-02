use std::collections::HashMap;
use std::{fs, println};

pub fn dusty_shed() {
    println!("=== Day 1: Dusty Shed ===");
    let mut manifest = HashMap::new();
    let contents = fs::read_to_string("src/inputs/day1.txt").unwrap();
    let ids: Vec<&str> = contents.split('\n').collect();
    
    for id in ids {
        if manifest.contains_key(id){
            let val = manifest.get_mut(id).unwrap();
            *val += 1;
        } else if id != "" {
            manifest.insert(id, 1);
        }
    }
    
    let mut results = Vec::from_iter(manifest.iter());
    results.sort_by(|x, y| y.1.cmp(&x.1));
    let i: usize = results.iter().count();
    println!("Least: {}", results[0].0.parse::<i32>().unwrap() * results[1].0.parse::<i32>().unwrap() * results[2].0.parse::<i32>().unwrap()); // UGGO!!!
    println!("Least: {}", results[i-1].0.parse::<i32>().unwrap() * results[i-2].0.parse::<i32>().unwrap() * results[i-3].0.parse::<i32>().unwrap()); // GROSS!!!
}