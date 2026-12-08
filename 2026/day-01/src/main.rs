use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::{Read, Result};
use util::*;

use itertools::Itertools;

fn main() -> Result<()> {
    let test = false;

    let input = load_input(test);

    let mut labels: Vec<u32> = vec![0; 1000];

    input
        .lines()
        .filter_map(|l| {
            if l.is_empty() {
                None
            } else {
                Some(l.parse::<usize>().expect("Couldn't parse number"))
            }
        })
        .for_each(|n| labels[n] += 1);

    let mut max_labels: Vec<(usize, u32)> = vec![(0, 0); 3];
    let mut min_labels: Vec<(usize, u32)> = vec![(0, 1000); 3];

    labels.iter().enumerate().for_each(|(label, &count)| {
        if count > max_labels[0].1 {
            max_labels[0] = (label, count);
            max_labels.sort_by_key(|t| t.1);
            println!(
                "HIGH: inserting ({},{}) and getting [{}]",
                label,
                count,
                max_labels
                    .iter()
                    .map(|t| format!("({},{})", t.0, t.1))
                    .format(",")
            )
        }
        if count < min_labels[2].1 && count != 0 {
            min_labels[2] = (label, count);
            min_labels.sort_by_key(|t| t.1);
            println!(
                "LOW: inserting ({},{}) and getting [{}]",
                label,
                count,
                min_labels
                    .iter()
                    .map(|t| format!("({},{})", t.0, t.1))
                    .format(",")
            )
        }
    });

    // assume there are only three most common IDs
    let p1: usize = max_labels.iter().map(|t| t.0).product();
    let p2: usize = min_labels.iter().map(|t| t.0).product();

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
