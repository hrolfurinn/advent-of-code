use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::{Read, Result};
use util::*;

use itertools::Itertools;

fn main() -> Result<()> {
    let test = false;

    let input = load_input(test);

    // What I'd like to do in p1 is to view the grid as a binary
    // string:
    // for each 1 in grid:
    //   for each 1 in same row, to the right
    //      candidate_square
    //      grid ^ candidate_square
    //
    //  but i suppose binary is unnecessary, i just dot product
    //  the current row with the one (x2-x1) below it. or no,
    //  just literally check those two points below
    let mut p1: u64 = 0;
    let p2: u64 = 0;

    let grid = Grid::parse(input);

    for (point, val) in &grid {
        if val != &b'#' {
            continue;
        }
        dbg!(point);
        let mut steps = 1;
        // we don't need to check further right than the grid size will allow
        while grid.contains(point + (E * steps)) && grid.contains(point + (S * steps)) {
            if grid[point + (E * steps)] == b'#'
                && grid[point + (S * steps)] == b'#'
                && grid[point + (SE * steps)] == b'#'
            {
                p1 += 1
            }
            steps += 1;
        }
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
