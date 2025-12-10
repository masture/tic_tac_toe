use std::io::{self, BufRead};
use std::fmt;

// Enum for Cell states
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    X,
    O,
}

// Implement Display for Cell to print nicely
impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cell::Empty => write!(f, "☐"),
            Cell::X => write!(f, "\x1b[1mX\x1b[0m"),
            Cell::O => write!(f, "\x1b[1mO\x1b[0m"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]  // Add Debug here
enum Player {
    X,
    O,
}

// Struct for Board, owning the 3x3 grid
struct Board {
    cells: [[Cell; 3]; 3],
}

// Methods for Board
impl Board {
    // Constructor
    fn new() -> Self {
        Board {
            cells: [[Cell::Empty; 3]; 3],
        }
    }

    // Display the board (immutable borrow)
    fn display(&self) {
        println!("  0 1 2");
        for (i, row) in self.cells.iter().enumerate() {
            print!("{} ", i);
            for &cell in row.iter() {
                print!("{} ", cell);
            }
            println!();
        }
    }

    // Make a move (mutable borrow)
    fn make_move(&mut self, player: Player, row: usize, col: usize) -> Result<(), &'static str> {
        if row > 2 || col > 2 {
            return Err("Out of bounds");
        }
        if self.cells[row][col] != Cell::Empty {
            return Err("Cell occupied");
        }
        self.cells[row][col] = match player {
            Player::X => Cell::X,
            Player::O => Cell::O,
        };
        Ok(())
    }

    // Check for winner (immutable borrow)
    fn check_winner(&self) -> Option<Player> {
        // Helper to check if three cells match and are not empty
        let check_line = |a: Cell, b: Cell, c: Cell| -> Option<Player> {
            if a == b && b == c && a != Cell::Empty {
                match a {
                    Cell::X => Some(Player::X),
                    Cell::O => Some(Player::O),
                    _ => None,
                }
            } else {
                None
            }
        };

        // Rows
        for row in self.cells.iter() {
            if let Some(w) = check_line(row[0], row[1], row[2]) {
                return Some(w);
            }
        }

        // Columns
        for col in 0..3 {
            if let Some(w) = check_line(self.cells[0][col], self.cells[1][col], self.cells[2][col]) {
                return Some(w);
            }
        }

        // Diagonals
        if let Some(w) = check_line(self.cells[0][0], self.cells[1][1], self.cells[2][2]) {
            return Some(w);
        }
        if let Some(w) = check_line(self.cells[0][2], self.cells[1][1], self.cells[2][0]) {
            return Some(w);
        }

        None
    }

    // Check if board is full (immutable borrow)
    fn is_full(&self) -> bool {
        self.cells.iter().all(|row| row.iter().all(|&cell| cell != Cell::Empty))
    }
}

fn main() {
    let mut board = Board::new();
    let mut current_player = Player::X;

    loop {
        board.display();
        println!("Player {:?}'s turn. Enter row and col (e.g., 0 1):", current_player);

        let stdin = io::stdin();
        let mut line = String::new();
        stdin.lock().read_line(&mut line).expect("Failed to read line");
        let inputs: Vec<usize> = line.trim().split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();

        if inputs.len() != 2 {
            println!("Invalid input. Try again.");
            continue;
        }

        let row = inputs[0];
        let col = inputs[1];

        match board.make_move(current_player, row, col) {
            Ok(_) => {
                if let Some(winner) = board.check_winner() {
                    board.display();
                    println!("Player {:?} wins!", winner);
                    break;
                }
                if board.is_full() {
                    board.display();
                    println!("It's a draw!");
                    break;
                }
                // Switch player
                current_player = match current_player {
                    Player::X => Player::O,
                    Player::O => Player::X,
                };
            }
            Err(msg) => {
                println!("Error: {}. Try again.", msg);
            }
        }
    }
}