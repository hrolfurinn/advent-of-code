use itertools::Itertools;
use std::collections::HashSet;
use std::fs::read_to_string;
use std::io::Read;
use util::*;

fn get_instruction(line: &str) -> usize {
    let line_len = line.len();
    let padding = "?".repeat(line_len);
    let padded_line = format!("{}{}", line, padding); // ugly
    'lengthloop: for instruction_length in 1..=line_len - 1 {
        let mut instruction = vec!['?'; instruction_length];
        for copy_no in 0..=line_len / instruction_length {
            let copy: Vec<char> = padded_line
                [copy_no * instruction_length..(copy_no + 1) * instruction_length]
                .chars()
                .collect();
            let Ok(new_instruction) = instruction
                .iter()
                .zip(copy)
                .map(|(&i, c)| match (i, c == i, c) {
                    ('?', false, _) => Ok(c),
                    (_, false, '?') => Ok(i),
                    (_, true, _) => Ok(i),
                    _ => Err("Darn"),
                })
                .collect::<Result<Vec<char>, &str>>()
            else {
                continue 'lengthloop;
            };
            instruction = new_instruction;
        }
        return instruction_length;
    }
    return line_len;
}

fn main() {
    let test = false;
    let input = load_input(test);
    let mut p1 = 0;
    for line in input.lines().filter(|l| !l.is_empty()) {
        p1 += get_instruction(line);
    }
    let p2 = get_instruction(input.split('\n').join("").as_str());
    println!("p1: {p1}");
    println!("p2: {p2}");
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
