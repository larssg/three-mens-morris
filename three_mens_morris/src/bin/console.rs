//! Console front-end for Three Men's Morris.

use std::io::{self, Write};
use three_mens_morris::game::*;

fn render_board(board: &Board) {
    println!();
    println!("   Board          Reference");
    for row in 0..3 {
        let marks: Vec<String> = (0..3)
            .map(|c| board[row * 3 + c].symbol().to_string())
            .collect();
        let refs: Vec<String> = (0..3).map(|c| (row * 3 + c + 1).to_string()).collect();
        println!(" {}      {}", marks.join(" | "), refs.join(" | "));
        if row < 2 {
            println!("---+---+---    ---+---+---");
        }
    }
    println!();
}

/// Prompt for a 1-9 square. `validate` returns `Err(message)` for an invalid
/// (but in-range) choice, or `Ok(())` to accept the 0-based index.
fn prompt_square(message: &str, validate: impl Fn(usize) -> Result<(), String>) -> usize {
    loop {
        print!("{message}");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            panic!("input closed");
        }
        match input.trim().parse::<usize>() {
            Ok(n) if (1..=9).contains(&n) => {
                let index = n - 1;
                match validate(index) {
                    Ok(()) => return index,
                    Err(error) => println!("{error}"),
                }
            }
            _ => println!("Please enter a number from 1 to 9."),
        }
    }
}

fn human_move(board: &Board, player: Cell, last_move: Option<Move>) -> Move {
    if count(board, player) < 3 {
        let to = prompt_square(
            &format!("Player {}, choose a position (1-9): ", player.symbol()),
            |index| {
                if board[index] == Cell::Empty {
                    Ok(())
                } else {
                    Err("That spot is taken.".to_string())
                }
            },
        );
        return Move { from: None, to };
    }

    let legal = generate_moves(board, player, last_move);
    println!(
        "Player {}, all 3 pieces are placed. Move one to an adjacent free square.",
        player.symbol()
    );

    let src = prompt_square("Which piece do you want to move? ", |index| {
        if board[index] != player {
            Err("Choose one of your own pieces.".to_string())
        } else if legal.iter().any(|m| m.from == Some(index)) {
            Ok(())
        } else {
            Err("That piece has no legal move. Choose another.".to_string())
        }
    });

    let destinations: Vec<usize> = legal
        .iter()
        .filter(|m| m.from == Some(src))
        .map(|m| m.to)
        .collect();

    let to = prompt_square("Move it to which adjacent free square? ", |index| {
        if destinations.contains(&index) {
            Ok(())
        } else {
            let mut sorted = destinations.clone();
            sorted.sort_unstable();
            let options: Vec<String> = sorted.iter().map(|d| (d + 1).to_string()).collect();
            Err(format!(
                "You can only move to an adjacent free square ({}).",
                options.join(", ")
            ))
        }
    });

    Move {
        from: Some(src),
        to,
    }
}

fn ask_yes_no(question: &str) -> bool {
    loop {
        print!("{question}");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            panic!("input closed");
        }
        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please answer y or n."),
        }
    }
}

fn main() {
    println!("Welcome to Three Men's Morris!");
    println!("Each player has 3 pieces. Place them first, then move a piece to an");
    println!("adjacent free square each turn (you can't undo your last move).");
    println!("Line up your 3 pieces to win.");

    let computer = [
        ask_yes_no("Should the computer play X? (y/n): "),
        ask_yes_no("Should the computer play O? (y/n): "),
    ];

    let mut board = [Cell::Empty; 9];
    let mut last_moves: [Option<Move>; 2] = [None, None];
    let mut player = Cell::X;

    for _ in 0..MOVE_LIMIT {
        render_board(&board);
        let idx = player.index();

        if generate_moves(&board, player, last_moves[idx]).is_empty() {
            println!(
                "Player {} has no legal moves. Player {} wins!",
                player.symbol(),
                player.other().symbol()
            );
            return;
        }

        let mv = if computer[idx] {
            println!("Computer ({}) is thinking...", player.symbol());
            let mv = best_move(&board, player, last_moves, 8).expect("a legal move exists");
            println!("Computer ({}) {}.", player.symbol(), describe_move(mv));
            mv
        } else {
            human_move(&board, player, last_moves[idx])
        };

        apply_move(&mut board, player, mv);
        last_moves[idx] = Some(mv);

        if let Some(winner) = check_winner(&board) {
            render_board(&board);
            println!("Player {} wins!", winner.symbol());
            return;
        }

        player = player.other();
    }

    render_board(&board);
    println!("Move limit reached. It's a draw!");
}
