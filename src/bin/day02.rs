use std::fs;

const INPUT_FILE: &str = "input_d02.txt"; // Input file name
const COLORS : &[char] = &['r', 'o', 'y', 'g', 'b', 'v']; // List of colors
const MODULUS : u32 = COLORS.len() as u32; // Number of colors, used for wrapping around

fn color_code(color: char) -> u32 {
    COLORS
        .iter()
        .position(|&c| c == color)
        .unwrap_or_else(|| panic!("Invalid color code {color}")) as u32 // Get the index of the color in the COLORS array, or panic if not found
}

fn main() {
    let raw_input = fs::read_to_string(INPUT_FILE).expect("Failed to read input file");
    let instructions = raw_input.trim(); // Remove any leading/trailing whitespace

    // let word_size = word_size(&instructions);
    // println!("The size of the word is: {}", word_size);

    let distance = calculate_distance_in_instructions(instructions);
    println!("Total distance is: {}", distance);
}


fn distance_between_colors(color1: char, color2: char) -> u32 {
    let code1 = color_code(color1);
    let code2 = color_code(color2) ;

    return if code2 > code1 {
        (code2 - code1) as u32
    } else {
        MODULUS - code1 + code2 as u32
    };
}

fn calculate_distance_in_instructions(instructions: &str) -> u32 {
    // In the example says "vvvvvv" and 35, i forgot that we always start on red,
    // therefore fix the initial station
    let mut previous_station = 'r'; // Initialize to the first color
    let mut distance: u32 = 0; // Accumulator for the total distance

    
    for current_station in instructions.chars(){
        let step = distance_between_colors(previous_station, current_station);
        // println!("Distance from {} to {}     is: {}", previous_station, current_station, step);
        distance += step; // Add the distance to the total
        previous_station = current_station; // Update the previous station to the current one for the next iteration
    }

    return distance;
}

// fn word_size(instructions: &str) -> usize {
//     let instr_len = instructions.chars().count();
//
//     let word_size = (1..=instr_len / 2)
//         .filter(|&size| instr_len % size == 0)
//         .find(|&size| instructions[..size].repeat(instr_len / size) == instructions) // Correct to match sizes in instructions
//         .unwrap_or(instr_len); // In rust we use x..y for an inclusive range
//
//
//     // println!("The size of the word is: {}", word_size); // Probably useless as the operation itself will be really cheap, but useful for proving the repeating numbers
//     return word_size;
// }


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_between_colors() {
        assert_eq!(distance_between_colors('r', 'o'), 1);
        assert_eq!(distance_between_colors('o', 'r'), 5);
        assert_eq!(distance_between_colors('o', 'o'), 6);
        assert_eq!(distance_between_colors('r', 'v'), 5);
    }

    #[test]
    fn test_example_input() {
        assert_eq!(calculate_distance_in_instructions("roygbv"), 11);
        assert_eq!(calculate_distance_in_instructions("vbgyor"), 30);
        assert_eq!(calculate_distance_in_instructions("vvvvvv"), 35);
    }
}