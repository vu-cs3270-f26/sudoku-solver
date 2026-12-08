// Yufei (Caitlin) Kuang
// yufei.kuang@vanderbilt.edu

use std::io;
use std::fs;

/**
* Main to run Sudoku solver.
*/
fn main() {
    let mut sudoku = Sudoku::new();
    let mut file_name = String::new();

    println!("Enter puzzle text file (assumes file is in \"txt\" folder).");
    println!("Pressing <Enter> will run the file \"sudoku-test1.txt\".");

    io::stdin().read_line(&mut file_name).expect("Failed to read line");

    file_name = file_name.trim().to_string();

    if file_name.is_empty() {
        file_name = "sudoku-test1.txt".to_string();
    }

    if !sudoku.load_from_file(&("txt/".to_owned() + &file_name)) {
        println!("ERROR: Could not load puzzle from file.");
        return;
    }

    println!("\nPuzzle:\n");
    println!("{}", sudoku.to_string());

    let result = sudoku.solve();

    if result {
        println!("Solution:\n");
        println!("{}", sudoku.to_string());
    } else {
        println!("This puzzle has no solution.\n");
    }
}

/**
* Global constants. DIM is both the number of columns and the number of rows, and GRID_SIZE is the
* dimension of a single grid.
*/
const DIM: usize = 9;
const GRID_SIZE: usize = 3;

/**
* Public Sudoku struct.
*/
#[derive(Debug)]
pub struct Sudoku {
    my_sudoku: [[u32; DIM]; DIM],
}

/**
* Implementation of Sudoku.
*/
impl Sudoku {
    /**
    * Creates a new Sudoku that sets a puzzle with 81 zeroes.
    */
    pub fn new() -> Sudoku {
        Sudoku {
            my_sudoku: [[0; DIM]; DIM],
        }
    }

    /**
    * Loads the puzzle from a given file.
    *
    * @param   self        This Sudoku instance.
    * @param   file_name   Name of the file.
    * @return              True if the file was successfully loaded, false otherwise.
    */
    pub fn load_from_file(&mut self, file_name: &str) -> bool {
        let contents = fs::read_to_string(file_name).expect("Failed to read file");

        for (row, line) in contents.lines().enumerate() {
            for (col, num) in line.split_whitespace().enumerate() {
                self.my_sudoku[row][col] = num.parse::<u32>().unwrap();
            }
        }

        true
    }

    /*
    * Returns a ready-to-print string of this sudoku.
    *
    * @param    self    This Sudoku instance.
    * @return           String version of the sudoku.
    */
    pub fn to_string(&mut self) -> String {
        let mut sudoku_string = String::new();

        for i in 0..DIM {
            if i % GRID_SIZE == 0 {
                sudoku_string.push_str("+-------+-------+-------+\n");
            }

            for j in 0..DIM {
                if j % GRID_SIZE == 0 {
                    sudoku_string.push_str("| ");
                }

                if self.my_sudoku[i][j] == 0 {
                    sudoku_string.push_str("  ");
                } else {
                    sudoku_string.push_str(&self.my_sudoku[i][j].to_string());
                    sudoku_string.push_str(" ");
                }
            }

            sudoku_string.push_str("|\n");
        }

        sudoku_string.push_str("+-------+-------+-------+\n");
        sudoku_string
    }

    /*
    * Checks if the given value at the given position is valid according to Sudoku rules.
    *
    * @param    self    This Sudoku instance.
    * @param    val     The value to be placed at this position.
    * @param    row     The row number of this position in the sudoku.
    * @param    col     The column number of this position in the sudoku.
    * @return           True if the value is valid at this position, false otherwise.
    */
    fn valid_pos(&mut self, val: u32, row: usize, col: usize) -> bool {
        for i in 0..DIM {
            if self.my_sudoku[row][i] == val {
                return false;
            }

            if self.my_sudoku[i][col] == val {
                return false;
            }
        }

        let start_row = (row / GRID_SIZE) * GRID_SIZE;
        let start_col = (col / GRID_SIZE) * GRID_SIZE;
        let end_row = start_row + GRID_SIZE;
        let end_col = start_col + GRID_SIZE;

        for a in start_row..end_row {
            for b in start_col..end_col {
                if self.my_sudoku[a][b] == val {
                    return false;
                }
            }
        }

        true
    }

    /*
    * Recursive helper method to test different values from the given position.
    *
    * @param    self    This Sudoku instance.
    * @param    row     The row index of the position.
    * @param    col     The column index of the position.
    * @return           True if every position after this one (including this one) up to the end of
    *                   the sudoku has been filled with a valid value, false otherwise.
    */
    fn solve_helper(&mut self, mut row: usize, mut col: usize) -> bool {
        if row == (DIM - 1) && col == DIM {
            return true;
        }

        if col == DIM {
            row += 1;
            col = 0;
        }

        if self.my_sudoku[row][col] != 0 {
            return self.solve_helper(row, col + 1);
        } else {
            for i in 1..=9 {
                if self.valid_pos(i, row, col) {
                    self.my_sudoku[row][col] = i;
                    if self.solve_helper(row, col + 1) {
                        return true;
                    } else {
                        self.my_sudoku[row][col] = 0;
                    }
                }
            }
        }

        false
    }

    /*
    * Sudoku solver. Starts recursion from position [0, 0] and tries to solve the sudoku.
    *
    * @param    self    This Sudoku instance.
    * @return           True if the sudoku can be solved, false otherwise.
    */
    pub fn solve(&mut self) -> bool {
        self.solve_helper(0, 0)
    }
}

/**
* Implementation of PartialEq for Sudoku.
*/
impl PartialEq for Sudoku {
    /*
    * Compares an object against this Sudoku for equality.
    *
    * @param    self    This Sudoku instance.
    * @param    other   Another Sudoku instance to compare against.
    * @return           True if the contents of this Sudoku are the same as those of the other
                        Sudoku, false otherwise.
    */
    fn eq(&self, other: &Sudoku) -> bool {
        for i in 0..DIM {
            for j in 0..DIM {
                if self.my_sudoku[i][j] != other.my_sudoku[i][j] {
                    return false;
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equals_method() {
        let mut sudoku = Sudoku::new();
        sudoku.load_from_file("txt/sudoku-test1.txt");
        let mut solution = Sudoku::new();
        solution.load_from_file("txt/sudoku-test1-solution.txt");

        let mut sudoku_copy = Sudoku::new();
        sudoku_copy.load_from_file("txt/sudoku-test1.txt");
        let mut solution_copy = Sudoku::new();
        solution_copy.load_from_file("txt/sudoku-test1-solution.txt");

        assert_eq!(sudoku, sudoku);
        assert_eq!(sudoku, sudoku_copy);

        assert_eq!(solution, solution);
        assert_eq!(solution, solution_copy);

        assert_ne!(sudoku, solution);
        assert_ne!(solution, sudoku);
    }

    #[test]
    fn solve_test_1() {
        let mut sudoku = Sudoku::new();
        sudoku.load_from_file("txt/sudoku-test1.txt");
        let mut solution = Sudoku::new();
        solution.load_from_file("txt/sudoku-test1-solution.txt");

        let result = sudoku.solve();

        assert!(result);
        assert_eq!(sudoku, solution);
    }

    #[test]
    fn solve_test_2() {
        let mut sudoku = Sudoku::new();
        sudoku.load_from_file("txt/sudoku-test2.txt");
        let mut solution = Sudoku::new();
        solution.load_from_file("txt/sudoku-test2-solution.txt");

        let result = sudoku.solve();

        assert!(result);
        assert_eq!(sudoku, solution);
    }

    #[test]
    fn solve_impossible() {
        let mut sudoku = Sudoku::new();
        sudoku.load_from_file("txt/sudoku-impossible.txt");

        let result = sudoku.solve();

        assert!(!result);
    }
}