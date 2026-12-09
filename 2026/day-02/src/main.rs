use counter::Counter;
use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::{Read, Result};

fn char_map(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Weird char"),
    }
}

fn main() -> Result<()> {
    let test = false;

    let input = load_input(test);
    let input = input.lines().next().expect("expecting one line");

    // I'm pretty sure this is just modular arithmetic
    // roygbv is the order
    let p1 = input.chars().map(char_map).fold(0 as i32, |acc, n| {
        // fucking google AI gave me the (n-1) % k trick
        // to get the full-cycle remainder
        acc + ((n - (acc.rem_euclid(6)) - 1).rem_euclid(6) + 1)
    });

    // For part 2, all the requisite information is contained in the
    // counter for each letter. We can multiply the total counts by 6
    // to get the dominant term. That counts the long leaps.
    // The problem then becomes the "entry"
    // into each letter class. If we sort the full remainder (i.e. 0 mod 6
    // = 6), we have that the longest path is going to follow a descending
    // sort.
    let char_counter = input
        .chars()
        .map(char_map)
        .collect::<Counter<i32>>()
        .into_map();

    // we ignore 0 in the key path, imagine
    // ignoring all steps on the r at the start, they will
    // not affect the outcome
    let key_path: Vec<i32> = (1..=5)
        .rev()
        .filter(|val| char_counter.contains_key(val))
        .collect();

    let p2: usize = char_counter
        .iter()
        .map(|(&k, v)| 
            (v - (if k == 0 {
                0
                // we don't need to "enter" the 0s/rs
            } else {
                1
            })) * 6
        ) // we jump 6 times for each non-entry
        .sum::<usize>()
            // sorry to dupe the below :)
        + key_path.iter().fold(0 as i32, |acc, n| {
            // fucking google AI gave me the (n-1) % k trick
            // to get the full-cycle remainder
            acc + ((n - (acc.rem_euclid(6)) - 1).rem_euclid(6) + 1)
        }) as usize;

    println!("p1: {p1}");
    println!("p2: {p2}");

    Ok(())
}

fn load_input(test: bool) -> String {
    let path = if let Some(arg) = std::env::args().nth(1) {
        if arg == "--default-input" {
            if test {
                "./input/sample_input.txt"
            } else {
                "./input/input.txt"
            }
            .to_string()
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    if path != "" {
        read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("Failed to read input file: {e}");
            std::process::exit(1);
        })
    } else {
        // FIXME: does this do anything?
        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer).unwrap();
        buffer
    }
}
