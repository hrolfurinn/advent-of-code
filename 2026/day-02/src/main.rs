use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::{Read, Result};

fn main() -> Result<()> {
    let test = false;

    let input = load_input(test);
    let input = input.lines().next().expect("expecting one line");

    // I'm pretty sure this is just modular arithmetic
    // roygbv is the order
    let p1 = input
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Weird char"),
        })
        .fold(0 as i32, |acc, n| {
            // fucking google AI gave me the (n-1) % k trick
            // to get the full-cycle remainder
            acc + ((n - (acc.rem_euclid(6)) - 1).rem_euclid(6) + 1)
        });

    println!("p1: {p1}");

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
