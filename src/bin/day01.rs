// use std:::collections::BTreeMap;
use std::fs;
use std::collections::HashMap;
// use std::io;

const N : usize = 3; // Number of most repeated numbers to consider

fn main() {



    

    // Have to first, filter a list with the aparitions of the id's ant its repetitions

    // Read the input file as text formated
    let content : String = fs::read_to_string( "input_d01.txt").unwrap();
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
        |a: &(u64, u64), b: &(u64, u64)| b.1.cmp(&a.1)
        // b.1 selects the value itself of u64, same for a thats the seccond element (i think)
    ); 

    let product: u64 = ranked.iter()
        .take(N)
        .map(|(num, _)| *num) // The first element working as index
        .product();

    
    println!("The product of the first {} most repeated numbers is: {}", N, product);
}