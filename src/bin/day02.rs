use std::fs;

fn main() {
    // let instructions = fs::read_to_string("input_d02.txt").expect("Failed to read input file");
    let instructions : String = "abcabcabc".to_string(); // test for check if word repeat realy works

    // Seens that the string may be unique, but have to patch as .len() is bit length not character length
    let instr_len = instructions.chars().count();

    let word_size = (1..=instr_len / 2)
        .filter(|&size| instr_len % size == 0)
        .find(|&size| instructions[..size].repeat(instr_len / size) == instructions) // Correct to match sizes in instructions
        .unwrap_or(instr_len); // In rust we use x..y for an inclusive range


    println!("The size of the word is: {}", word_size); // Probably useless as the operation itself will be really cheap, but useful for proving the repeating numbers
    
}