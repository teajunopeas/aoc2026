use std::fs;

fn main() {
    let instructions = fs::read_to_string("input_d02.txt").expect("Failed to read input file");

    // Not critical, but we can guess the size of the word by trying divisors
    let instr_len = instructions.len();

    let word_size = (1..=instr_len / 2)
        .filter(|&size| instr_len % size == 0)
        .find(|&size| instructions[..size].repeat(instr_len / size) == instructions)
        .unwrap_or(instr_len); // In rust we use x..y for an inclusive range


    println!("The size of the word is: {}", word_size); // Probably useless as the operation itself will be really cheap, but useful for proving the repeating numbers
    
}