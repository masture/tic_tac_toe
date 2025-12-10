use colored::*;
use std::io::{self, BufRead};
use std::fmt;

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    X,
    O,
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cell::Empty => write!(f, " "),
            Cell::X => write!(f, "{}", "X".red().bold()),
            Cell::O => write!(f, "{}", "O".blue().bold()),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Player {
    X,
    O,
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Player::X => write!(f, "{}", "X".red().bold()),
            Player::O => write!(f, "{}", "O".blue().bold()),
        }
    }
}

struct Board {
    cells: [[Cell; 3]; 3],
}

impl Board {
    fn new() -> Self {
        Board {
            cells: [[Cell::Empty; 3]; 3],
        }
    }

fn display(&self) {
    // Clear screen (optional, looks cleaner)
    print!("\x1B[2J\x1B[1;1H");

    println!("{}", "     Tic-Tac-Toe     ".on_bright_white().black().bold());
    println!("{}", "   ╔═══╦═══╦═══╗     ".cyan());
    
    for (i, row) in self.cells.iter().enumerate() {
        print!(" {} ║", i.to_string().cyan().bold());
        for (j, &cell) in row.iter().enumerate() {
            let symbol = match cell {
                Cell::Empty => "   ".to_string(),
                Cell::X     => " X ".red().bold().to_string(),
                Cell::O     => " O ".blue().bold().to_string(),
            };
            print!("{}", symbol);
            print!("{}", if j < 2 { "║" } else { "║" }.cyan());
        }
        println!(" {} ", i.to_string().cyan().bold());

        if i < 2 {
            println!("{}", "   ╠═══╬═══╬═══╣     ".cyan());
        }
    }
    println!("{}", "   ╚═══╩═══╩═══╝     ".cyan());
    println!("{}", "     0   1   2       ".cyan().bold());
    println!();
}

    fn make_move(&mut self, player: Player, row: usize, col: usize) -> Result<(), &'static str> {
        if row > 2 || col > 2 {
            Err("Position out of bounds! Use 0-2.")
        } else if self.cells[row][col] != Cell::Empty {
            Err("That cell is already taken!")
        } else {
            self.cells[row][col] = match player {
                Player::X => Cell::X,
                Player::O => Cell::O,
            };
            Ok(())
        }
    }

    fn check_winner(&self) -> Option<Player> {
        let lines = [
            // rows
            [(0,0),(0,1),(0,2)], [(1,0),(1,1),(1,2)], [(2,0),(2,1),(2,2)],
            // columns
            [(0,0),(1,0),(2,0)], [(0,1),(1,1),(2,1)], [(0,2),(1,2),(2,2)],
            // diagonals
            [(0,0),(1,1),(2,2)], [(0,2),(1,1),(2,0)],
        ];

        for &[(r1,c1), (r2,c2), (r3,c3)] in &lines {
            let a = self.cells[r1][c1];
            let b = self.cells[r2][c2];
            let c = self.cells[r3][c3];
            if a != Cell::Empty && a == b && b == c {
                return match a {
                    Cell::X => Some(Player::X),
                    Cell::O => Some(Player::O),
                    Cell::Empty => None,
                };
            }
        }
        None
    }

    fn is_full(&self) -> bool {
        self.cells.iter().all(|row| row.iter().all(|&cell| cell != Cell::Empty))
    }
}

fn main() {
    println!("{}", "Welcome to Tic-Tac-Toe!".green().bold());
    println!("{}", "Player X goes first.\n".yellow());

    let mut board = Board::new();
    let mut current_player = Player::X;

    loop {
        board.display();
        println!("{}", format!("Player {}'s turn!", current_player).bold().underline());

        let stdin = io::stdin();
        let mut input = String::new();
        stdin.lock().read_line(&mut input).expect("Failed to read");
        let coords: Vec<usize> = input
            .trim()
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();

        if coords.len() != 2 {
            println!("{}", "Please enter two numbers: row col (e.g. 1 2)".red());
            continue;
        }

        let row = coords[0];
        let col = coords[1];

        match board.make_move(current_player, row, col) {
            Ok(()) => {
                if let Some(winner) = board.check_winner() {
                    board.display();
                    println!("{}", format!("🎉 Player {} wins! 🎉", winner).green().bold());
                    break;
                }
                if board.is_full() {
                    board.display();
                    println!("{}", "It's a draw!".yellow().bold());
                    break;
                }
                current_player = if current_player == Player::X { Player::O } else { Player::X };
            }
            Err(e) => {
                println!("{}", format!("Invalid move: {}", e).red().bold());
            }
        }
    }

    println!("{}", "Thanks for playing!".magenta());
}