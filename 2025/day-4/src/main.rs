use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::{Read, Result};
use util::*;

use itertools::Itertools;

fn main() -> Result<()> {
    let test = false;

    let input = load_input(test);

    let mut p1: u64 = 0;
    let p2: u64 = 0;

    let grid = Grid::parse(input);

    for (point, val) in &grid {
        if val != &b'@' {
            continue;
        }
        let nonempty_neighbors = DIRECTIONS.iter().fold(0, |acc, &dir| {
            let neighbor = point + dir;
            println!("point {point} neighbor {neighbor}");

            acc + if !grid.contains(neighbor) {
                0
            } else if grid[neighbor] == b'@' {
                1
            } else {
                0
            }
        });
        if nonempty_neighbors < 4 {
            p1 += 1;
        };
    }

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
        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer).unwrap();
        buffer
    }
}
