/// For the seccond part, just iterate thougt every posible pair in the tres, not elegant solution in here just
/// a little bit of case handeling and ensure that if it stays outside early quit
use std::fs;

const INPUT_FILE: &str = "input_d03.txt"; // Input file name


fn count_grid_strait_squares(grid_str: &str) -> usize{
    let grid: Vec<Vec<bool>> = grid_str // Simplify the parsing of the grid into a 2D vector of booleans
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();
    
    // Probably could be square, but ill leave like this j i c
    let num_rows = grid.len();
    if num_rows == 0 {
        return 0;
    }
    let num_cols = grid[0].len();
    if num_cols == 0 {
        return 0;
    }

    let mut row_cols: Vec<Vec<usize>> = vec![Vec::new(); num_rows];

    // Build the lists of tree columns for each row
    for (r, row) in grid.iter().enumerate() {
        for (c, &is_tree) in row.iter().enumerate() {
            if is_tree {
                row_cols[r].push(c);
            }
        }
    }

    let mut squares = 0; // Acumulator for the squares
    for (r, row) in grid.iter().enumerate() {
        for (c, &is_tree) in row.iter().enumerate() {
            if !is_tree {
                continue; // Not relevant if i dont see any tree
            }

            for &c2 in &row_cols[r] {
                if c2 <= c {
                    continue; // Not interesting if already seen
                }
                let sqr_size = c2 - c; // Take advantage that squares has the same edge size, can look where are the others
                let r2 = r + sqr_size; // Row position of the possible other trees
                if r2 >= num_rows {
                    break; // A larger c2 only increases the row position
                }
                if grid[r2][c] && grid[r2][c2] {
                    squares += 1; // If both exist, then we've found a square
                }
            }
        }
    }
    return squares
}

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("Failed to read input file");
    let mut trees = 0;
    for line in input.lines() {
        for character in line.chars() {
            if character == '#' {
                trees += 1;
            }
        }
    }
    println!("Total amount of trees: {trees}");
    let total_squares = count_grid_strait_squares(&input);
    println!("Total grid-aligned squares: {total_squares}");
} 