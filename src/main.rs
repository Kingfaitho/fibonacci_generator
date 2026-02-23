// Fibonacci Sequence Generator
// This program generates the Fibonacci sequence up to a specified number of terms.
// Build a command-line interface (CLI) tool in Rust to generate the Fibonacci sequence up to a user-defined number of terms.
// F(n) = F(n-1) + F(n-2) with seed values F(0) = 0 and F(1) = 1.
// Example: If the user inputs 7, the output should be: 0, 1, 1, 2, 3, 5, 8

use std::io;

fn main() {
    println!("🔢Fibonacci Sequence Generator");
    println!("Enter the number of terms to generate:");

    let num_terms = match get_input_as_u32() {
        Some(value) => value,
        None => {
            println!("❌Invalid input. Please enter a positive integer.");
            return;
        }
    };

    if num_terms == 0 {
        println!("❌Number of terms must be greater than zero.");
        return;
    }

    let sequence = generate_fibonacci(num_terms);
    println!("✅ Fibonacci sequence ({} terms): {:?}", num_terms,sequence);
}


///Reads user input and tries to parse it as u32
fn get_input_as_u32() -> Option<u32> {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("❌Failed to read line");

    match input.trim().parse::<u32>() {
        Ok(value) => Some(value),
        Err(_) => None,
    }
}

    ///Generates Fibonacci sequence up to n terms
fn generate_fibonacci(n: u32) -> Vec<u64> {
    let mut sequence = Vec::new();

   if n >= 1 {
        sequence.push(0); //first term
    }
    if n >= 2 {
        sequence.push(1); //second term
    }

    for i in 2..n {
        let next = sequence[i as usize - 1] + sequence[i as usize - 2];
        sequence.push(next);
    }

    sequence
}