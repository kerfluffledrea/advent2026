use std::fs::{read_to_string};
use std::{println};

pub fn foggy_forest() {
    let tree_map : Vec<String> = read_to_string("src/inputs/day3.txt")
                .unwrap()  
                .lines()  
                .map(String::from)  
                .collect();

    let mut square_count : u32 = 0;
    
    let mut i : usize = 0;
    for line in &tree_map {
        let tree_indexes : Vec<usize> = line.match_indices("#")
                .map(|(i, _)|i)
                .collect();
        
        println!("NEWLINE {:?}", tree_indexes);
        if tree_indexes.len() >= 2 {
            for j in 0..tree_indexes.len() {
                for k in 0..tree_indexes.len(){
                    println!("j - {} | k - {}", j, k);
                    if j+k+1 < tree_indexes.len() {
                        square_count += check_for_square(&tree_map, &tree_indexes[j], &tree_indexes[j+k+1], &i);
                    }
                }
            }
        }
        i+=1;
    }

    println!("RESULT {}", square_count);
}

fn check_for_square(tree_map : &Vec<String>, tl : &usize, tr : &usize, y : &usize) -> u32 {
    println!("INPUTS - tl{}, tr{}, y{}", tl, tr, y);
    let bl_coords = (*tl, y + tr-tl);
    let br_coords = (*tr, y + tr-tl);

    if tree_map.len() - *y > tr-tl
        && tree_map[bl_coords.1].chars().nth(bl_coords.0) == Some('#')
        && tree_map[br_coords.1].chars().nth(br_coords.0) == Some('#') {
            println!("square found: {:?} {:?} {:?} {:?}", (tl, y), (tr, y), bl_coords, br_coords);
            return 1;
    }

    println!("square NOT found: {:?} {:?} {:?} {:?}", (tl, y), (tr, y), bl_coords, br_coords);
    return 0;
}