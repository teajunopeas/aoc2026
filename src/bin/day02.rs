use std::fs;



const INPUT_FILE: &str = "input_d02.txt"; // Input file name
const COLORS : &[char] = &['r', 'o', 'y', 'g', 'b', 'v']; // List of colors, maybe can be dinamicaly infeared, not practical cause we need order
const MODULUS: usize = COLORS.len(); // Number of colors, used for wrapping around

fn color_code(color: char) -> usize {
    COLORS
        .iter()
        .position(|&c| c == color)
        .unwrap_or_else(|| panic!("Invalid color code {color}")) // Get the index of the color in the COLORS array, or panic if not found
}

fn main() {
    let raw_input = fs::read_to_string(INPUT_FILE).expect("Failed to read input file");
    let instructions = raw_input.trim(); // Remove any leading/trailing whitespace

    // let word_size = word_size(&instructions);
    // println!("The size of the word is: {}", word_size);

    let distance = calculate_distance_in_instructions(instructions);
    println!("Total distance is: {}", distance);


    let max_distance = calculate_max_distance(instructions);
    println!("Maximum possible distance is: {}", max_distance);
} 




fn distance_between_colors(color1: char, color2: char) -> usize {
    let code1 = color_code(color1);
    let code2 = color_code(color2) ;

    if code2 > code1 {
        code2 - code1
    } else {
        MODULUS - code1 + code2
    }
}

fn calculate_distance_in_instructions(instructions: &str) -> usize {
    // In the example says "vvvvvv" and 35, i forgot that we always start on red,
    // therefore fix the initial station
    let mut previous_station = COLORS[0]; // Initialize to the first color
    let mut total_ditance: usize = 0; // Accumulator for the total distance

    
    for current_station in instructions.chars(){
        let step = distance_between_colors(previous_station, current_station);
        // println!("Distance from {} to {}     is: {}", previous_station, current_station, step);
        total_ditance += step; // Add the distance to the total
        previous_station = current_station; // Update the previous station to the current one for the next iteration
    }

    return total_ditance;
}

// There is a much simpler method than build the hole string, just calculate the backward distance from the starting color
// For a proof of why this greedy strategy is optimal, see [day02.md](../../docs/day02.md).
fn calculate_max_distance(instructions: &str) -> usize {
    let start_code: usize = color_code(COLORS[0]);
    let mut instruction_count = 0; // Acumulator for the instructions, highly likely early quit so its usefull
    for color in instructions.chars() {
        color_code(color);
        instruction_count += 1;
    }

    let mut seen_colors = [false; MODULUS]; // Can store an array of seen or not colors for early quit
    let mut distinct_color_count = 0;
    let mut max_backward_distance = 0;
    for color in instructions.chars() {
        let code = color_code(color);
        if seen_colors[code] {
            continue;
        }

        seen_colors[code] = true;
        distinct_color_count += 1;
        let backward_distance = (start_code + MODULUS - code) % MODULUS;
        max_backward_distance = max_backward_distance.max(backward_distance);

        if distinct_color_count == MODULUS {
            break;
        }
    }

    instruction_count * MODULUS - max_backward_distance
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

    #[test]
    fn test_calculate_max_distance() {
        assert_eq!(calculate_max_distance("roygbv"), 31);
        assert_eq!(calculate_max_distance("vvvvvv"), 35);
        assert_eq!(calculate_max_distance(""), 0);
    }

    #[test]
    fn test_all_color_combinations() {
        for &a in COLORS {
            for &b in COLORS {
                let d = distance_between_colors(a, b);

                assert!(d >= 1 && d <= MODULUS); // Ensure the distance is within the valid range

                let code_a = color_code(a);
                let code_b = color_code(b);

                assert_eq!((code_a + d) % MODULUS, code_b); // Verify that the distance calculation wraps around correctly*
            }
        }
    }
}