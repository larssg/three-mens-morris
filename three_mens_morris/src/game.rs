//! Core Three Men's Morris rules and AI, with no I/O.
//!
//! Each player has 3 pieces. While a player has fewer than 3 pieces on the
//! board they place a new one; once all 3 are placed they instead move one of
//! their pieces to a vacant *adjacent* square. A piece may not immediately
//! return to the square it just came from. First to line up all 3 wins.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Empty,
    X,
    O,
}

impl Cell {
    pub fn symbol(self) -> char {
        match self {
            Cell::Empty => ' ',
            Cell::X => 'X',
            Cell::O => 'O',
        }
    }

    pub fn other(self) -> Cell {
        match self {
            Cell::X => Cell::O,
            Cell::O => Cell::X,
            Cell::Empty => Cell::Empty,
        }
    }

    /// Index into per-player arrays (X = 0, O = 1).
    pub fn index(self) -> usize {
        match self {
            Cell::X => 0,
            _ => 1,
        }
    }
}

/// A move: `from` is `None` when placing a new piece, `Some(src)` when moving.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: Option<usize>,
    pub to: usize,
}

pub type Board = [Cell; 9];

pub const LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8], // rows
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8], // columns
    [0, 4, 8],
    [2, 4, 6], // diagonals
];

/// Adjacency for the classic Three Men's Morris board: the center connects to
/// every square, and the diagonals run only through the center.
pub const ADJACENCY: [&[usize]; 9] = [
    &[1, 3, 4],
    &[0, 2, 4],
    &[1, 4, 5],
    &[0, 4, 6],
    &[0, 1, 2, 3, 5, 6, 7, 8],
    &[2, 4, 8],
    &[3, 4, 7],
    &[4, 6, 8],
    &[4, 5, 7],
];

pub const MOVE_LIMIT: usize = 100; // safeguard against an endless movement-phase game

pub fn count(board: &Board, player: Cell) -> usize {
    board.iter().filter(|&&c| c == player).count()
}

pub fn check_winner(board: &Board) -> Option<Cell> {
    for line in LINES.iter() {
        let first = board[line[0]];
        if first != Cell::Empty && board[line[1]] == first && board[line[2]] == first {
            return Some(first);
        }
    }
    None
}

/// The three cells forming the winning line, if any.
pub fn winning_line(board: &Board) -> Option<[usize; 3]> {
    LINES.into_iter().find(|line| {
        let first = board[line[0]];
        first != Cell::Empty && board[line[1]] == first && board[line[2]] == first
    })
}

/// Return legal moves for `player`. `last_move` is that player's previous move,
/// used to forbid immediately reversing it during the movement phase.
pub fn generate_moves(board: &Board, player: Cell, last_move: Option<Move>) -> Vec<Move> {
    if count(board, player) < 3 {
        return (0..9)
            .filter(|&i| board[i] == Cell::Empty)
            .map(|to| Move { from: None, to })
            .collect();
    }

    // Movement phase: forbid reversing the player's previous move.
    let forbidden = last_move.and_then(|m| {
        m.from.map(|src| Move {
            from: Some(m.to),
            to: src,
        })
    });

    let mut moves = Vec::new();
    for src in 0..9 {
        if board[src] != player {
            continue;
        }
        for &dest in ADJACENCY[src] {
            let candidate = Move {
                from: Some(src),
                to: dest,
            };
            if board[dest] == Cell::Empty && Some(candidate) != forbidden {
                moves.push(candidate);
            }
        }
    }
    moves
}

pub fn apply_move(board: &mut Board, player: Cell, mv: Move) {
    if let Some(src) = mv.from {
        board[src] = Cell::Empty;
    }
    board[mv.to] = player;
}

pub fn undo_move(board: &mut Board, player: Cell, mv: Move) {
    board[mv.to] = Cell::Empty;
    if let Some(src) = mv.from {
        board[src] = player;
    }
}

pub fn describe_move(mv: Move) -> String {
    match mv.from {
        None => format!("places at position {}", mv.to + 1),
        Some(src) => format!("moves from {} to {}", src + 1, mv.to + 1),
    }
}

/// Heuristic for non-terminal positions, from the AI's perspective.
fn evaluate(board: &Board, ai: Cell) -> i32 {
    let opponent = ai.other();
    let mut score = 0;
    for line in LINES.iter() {
        let cells = [board[line[0]], board[line[1]], board[line[2]]];
        let ai_count = cells.iter().filter(|&&c| c == ai).count() as i32;
        let opp_count = cells.iter().filter(|&&c| c == opponent).count() as i32;
        if opp_count == 0 {
            score += ai_count;
        } else if ai_count == 0 {
            score -= opp_count;
        }
    }
    score
}

/// Depth-limited minimax with alpha-beta pruning. Returns (score, best move).
#[allow(clippy::too_many_arguments)]
fn minimax(
    board: &mut Board,
    player: Cell,
    ai: Cell,
    depth: i32,
    max_depth: i32,
    mut alpha: i32,
    mut beta: i32,
    last_moves: [Option<Move>; 2],
) -> (i32, Option<Move>) {
    if let Some(winner) = check_winner(board) {
        return if winner == ai {
            (100 - depth, None)
        } else {
            (depth - 100, None)
        };
    }
    if depth >= max_depth {
        return (evaluate(board, ai), None);
    }

    let moves = generate_moves(board, player, last_moves[player.index()]);
    if moves.is_empty() {
        // A player with no legal move loses.
        return if player == ai {
            (depth - 100, None)
        } else {
            (100 - depth, None)
        };
    }

    let opponent = player.other();
    let maximizing = player == ai;
    let mut best_score = if maximizing { i32::MIN } else { i32::MAX };
    let mut best = None;

    for mv in moves {
        apply_move(board, player, mv);
        let mut next_last = last_moves;
        next_last[player.index()] = Some(mv);
        let (score, _) = minimax(
            board,
            opponent,
            ai,
            depth + 1,
            max_depth,
            alpha,
            beta,
            next_last,
        );
        undo_move(board, player, mv);

        if maximizing {
            if score > best_score {
                best_score = score;
                best = Some(mv);
            }
            alpha = alpha.max(best_score);
        } else {
            if score < best_score {
                best_score = score;
                best = Some(mv);
            }
            beta = beta.min(best_score);
        }
        if beta <= alpha {
            break;
        }
    }

    (best_score, best)
}

/// The computer's chosen move for `player`, or `None` if it has no legal move.
/// `max_depth` controls how far it looks ahead (higher = stronger).
pub fn best_move(
    board: &Board,
    player: Cell,
    last_moves: [Option<Move>; 2],
    max_depth: i32,
) -> Option<Move> {
    let mut scratch = *board;
    let (_, mv) = minimax(
        &mut scratch,
        player,
        player,
        0,
        max_depth,
        i32::MIN,
        i32::MAX,
        last_moves,
    );
    mv
}
