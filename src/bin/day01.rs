// use std:::collections::BTreeMap;
use std::fs;
use std::collections::HashMap;
// use std::io::stdin;

// const N : usize = 3; // Number of most repeated numbers to consider

// fn read_number() -> u64 {
//     let mut input = String::new();
//     stdin().read_line(&mut input).expect("Failed to read line");
//     input.trim().parse::<u64>().expect("Please enter a valid number")
// }

const AMOUNT_OF_NUMBERS: usize = 3; // Number of most/least repeated numbers to consider
const INPUT_FILE: &str = "input_d01.txt"; // Input file name
const SORT_DESCENDING: bool = false; // Sort order: true for descending, false for ascending

fn main() {
    // Read the number of most repeated numbers to consider from user input
    // println!("Enter the number of most repeated numbers to consider:");
    // let amount_of_numbers = read_number() as usize; 

    // Have to first, filter a list with the aparitions of the id's ant its repetitions

    // Read the input file as text formated
    let content : String = fs::read_to_string( INPUT_FILE).unwrap();
    let mut counts : HashMap<u64, u64> = HashMap::new();

    // Split the text by interlines and transform to a numeric format
    for line in content.lines() {
        let num = line.parse::<u64>().unwrap(); // Read as an unsigned integer
        *counts.entry(num).or_insert(0) += 1; // Count the aparitions of each id, if not exist, insert 0 and add 1
    }

    // Initialize the vector of ranked elements by repetitions
    let mut ranked : Vec<(u64, u64)> = counts.into_iter().collect(); // Transform the HashMap into a vector of tuples

    // Sort the vector by the second element of the tuple (the count) in descending order
    ranked.sort_by(
        |a: &(u64, u64), b: &(u64, u64)| {
            if SORT_DESCENDING {
                b.1.cmp(&a.1) // Sort in descending order
            } else {
                a.1.cmp(&b.1) // Sort in ascending order
            }
        }
        // b.1 selects the value itself of u64, same for a thats the seccond element (i think)
    ); 

    // changed to 128 cause it explode to quick, not much multiplications here anyways
    let product: u128 = ranked.iter()
        .take(AMOUNT_OF_NUMBERS)
        .map(|(num, _)| *num as u128) // The first element working as index
        .product();

    
    let order_str: &str = if SORT_DESCENDING {
        "most"
    } else {
        "least"
    };
    
    println!("\nThe product of the first {} {} repeated numbers is: {}", AMOUNT_OF_NUMBERS, order_str, product);
}


