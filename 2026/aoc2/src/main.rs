use std::collections::HashMap;
use std::error::Error;
use std::{fs, println};

fn main() -> Result<(), Box<dyn Error>> {
    let filepath = "src/input.txt";
    let file = fs::read_to_string(filepath)?;

    let lines = file.lines();

    let ARRAY: Vec<char> = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut map: HashMap<char, i32> = HashMap::new();

    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let SIZE = 6;

    let mut distance: i32 = 0;
    // let mut curr_value: (char, i32) = ('b', 4);
    let mut instructs: Vec<char> = Vec::new();

    for l in lines {
        instructs = l.chars().collect();
    }

    for i in (0..instructs.len() - 1) {
        let curr_value = (instructs[i], *map.get(&instructs[i]).unwrap());

        for u in (0..(SIZE - 1)) {
            let look = ARRAY[((curr_value.1 - u) % SIZE) as usize];
            println!("Looking for {}, c_val {}, u, {}", look, curr_value.1, u);
            let found = false;
            let loc = 0;
            for j in (i + 1..instructs.len() - 1) {
                if instructs[j] == look {
                    found = true;
                    println!("Swapping, idx {}, {}", i + 1, j);
                    instructs.swap(i + 1, j);
                    break;
                }
            }
            if (found) {
                break;
            }
        }

        let next = instructs[i];

        let jump = if *v == curr_value.1 {
            SIZE
        } else if v - curr_value.1 > 0 {
            v - curr_value.1
        } else {
            SIZE - (curr_value.1 - v)
        };
        println!("c {:?}: jump {:?}", c, jump);
        distance += jump;
        curr_value = (c, *v);
    }

    return Ok(());
    println!("dist: {}", distance);
}
