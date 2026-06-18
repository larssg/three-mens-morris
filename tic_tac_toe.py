"""Three Men's Morris for the console.

Each player has 3 pieces. While a player has fewer than 3 pieces on the
board they place a new one; once all 3 are placed they instead move one of
their pieces to a vacant *adjacent* square. A piece may not immediately
return to the square it just came from. First to line up all 3 wins.
"""

LINES = [
    (0, 1, 2),
    (3, 4, 5),
    (6, 7, 8),  # rows
    (0, 3, 6),
    (1, 4, 7),
    (2, 5, 8),  # columns
    (0, 4, 8),
    (2, 4, 6),  # diagonals
]

# Adjacency for the classic Three Men's Morris board: the center connects to
# every square, and the diagonals run only through the center.
ADJACENCY = {
    0: {1, 3, 4},
    1: {0, 2, 4},
    2: {1, 4, 5},
    3: {0, 4, 6},
    4: {0, 1, 2, 3, 5, 6, 7, 8},
    5: {2, 4, 8},
    6: {3, 4, 7},
    7: {4, 6, 8},
    8: {4, 5, 7},
}

MAX_DEPTH = 8  # how far the computer looks ahead
MOVE_LIMIT = 100  # safeguard against an endless movement-phase game


def render_board(board):
    """Print the board next to a numbered reference map."""
    print()
    print("   Board          Reference")
    for i in range(3):
        marks = board[i * 3 : i * 3 + 3]
        refs = [str(i * 3 + j + 1) for j in range(3)]
        left = " " + " | ".join(marks)
        right = " " + " | ".join(refs)
        print(f"{left}      {right}")
        if i < 2:
            print("---+---+---    ---+---+---")
    print()


def check_winner(board):
    for a, b, c in LINES:
        if board[a] == board[b] == board[c] and board[a] != " ":
            return board[a]
    return None


def generate_moves(board, player, last_move=None):
    """Return legal (source, destination) moves; source is None when placing."""
    free = [i for i, spot in enumerate(board) if spot == " "]
    if board.count(player) < 3:
        return [(None, dest) for dest in free]

    # Movement phase: forbid reversing the player's previous move.
    forbidden = None
    if last_move is not None and last_move[0] is not None:
        forbidden = (last_move[1], last_move[0])

    moves = []
    for src in (i for i, spot in enumerate(board) if spot == player):
        for dest in ADJACENCY[src]:
            if board[dest] == " " and (src, dest) != forbidden:
                moves.append((src, dest))
    return moves


def apply_move(board, player, move):
    src, dest = move
    if src is not None:
        board[src] = " "
    board[dest] = player


def undo_move(board, player, move):
    src, dest = move
    board[dest] = " "
    if src is not None:
        board[src] = player


def describe_move(move):
    src, dest = move
    if src is None:
        return f"places at position {dest + 1}"
    return f"moves from {src + 1} to {dest + 1}"


def evaluate(board, ai_player):
    """Heuristic for non-terminal positions, from the AI's perspective."""
    opponent = "O" if ai_player == "X" else "X"
    score = 0
    for a, b, c in LINES:
        line = (board[a], board[b], board[c])
        if opponent not in line:
            score += line.count(ai_player)
        elif ai_player not in line:
            score -= line.count(opponent)
    return score


def minimax(board, player, ai_player, depth, alpha, beta, last_moves):
    """Depth-limited minimax with alpha-beta pruning."""
    winner = check_winner(board)
    if winner == ai_player:
        return 100 - depth, None
    if winner is not None:
        return depth - 100, None
    if depth >= MAX_DEPTH:
        return evaluate(board, ai_player), None

    moves = generate_moves(board, player, last_moves.get(player))
    if not moves:
        # A player with no legal move loses.
        return (depth - 100, None) if player == ai_player else (100 - depth, None)

    opponent = "O" if player == "X" else "X"
    maximizing = player == ai_player
    best_score = float("-inf") if maximizing else float("inf")
    best_move = None

    for move in moves:
        apply_move(board, player, move)
        next_last = dict(last_moves)
        next_last[player] = move
        score, _ = minimax(board, opponent, ai_player, depth + 1, alpha, beta, next_last)
        undo_move(board, player, move)

        if maximizing:
            if score > best_score:
                best_score, best_move = score, move
            alpha = max(alpha, best_score)
        else:
            if score < best_score:
                best_score, best_move = score, move
            beta = min(beta, best_score)
        if beta <= alpha:
            break

    return best_score, best_move


def prompt_square(message, is_valid):
    while True:
        choice = input(message).strip()
        if not choice.isdigit() or not 1 <= int(choice) <= 9:
            print("Please enter a number from 1 to 9.")
            continue
        index = int(choice) - 1
        error = is_valid(index)
        if error:
            print(error)
            continue
        return index


def get_human_move(board, player, last_move):
    if board.count(player) < 3:
        def free(index):
            return None if board[index] == " " else "That spot is taken."

        dest = prompt_square(f"Player {player}, choose a position (1-9): ", free)
        return (None, dest)

    legal = generate_moves(board, player, last_move)
    movable = {src for src, _ in legal}
    print(f"Player {player}, all 3 pieces are placed. Move one to an adjacent free square.")

    def own(index):
        if board[index] != player:
            return "Choose one of your own pieces."
        if index not in movable:
            return "That piece has no legal move. Choose another."
        return None

    src = prompt_square("Which piece do you want to move? ", own)
    destinations = {dest for s, dest in legal if s == src}

    def valid_dest(index):
        if index in destinations:
            return None
        options = ", ".join(str(d + 1) for d in sorted(destinations))
        return f"You can only move to an adjacent free square ({options})."

    dest = prompt_square("Move it to which adjacent free square? ", valid_dest)
    return (src, dest)


def get_computer_move(board, player, last_moves):
    print(f"Computer ({player}) is thinking...")
    _, move = minimax(board, player, player, 0, float("-inf"), float("inf"), last_moves)
    return move


def ask_yes_no(question):
    while True:
        answer = input(question).strip().lower()
        if answer in ("y", "yes"):
            return True
        if answer in ("n", "no"):
            return False
        print("Please answer y or n.")


def main():
    print("Welcome to Three Men's Morris!")
    print("Each player has 3 pieces. Place them first, then move a piece to an")
    print("adjacent free square each turn (you can't undo your last move).")
    print("Line up your 3 pieces to win.")

    computer = {
        "X": ask_yes_no("Should the computer play X? (y/n): "),
        "O": ask_yes_no("Should the computer play O? (y/n): "),
    }

    board = [" "] * 9
    last_moves = {"X": None, "O": None}
    player = "X"

    for _ in range(MOVE_LIMIT):
        render_board(board)

        if not generate_moves(board, player, last_moves[player]):
            opponent = "O" if player == "X" else "X"
            print(f"Player {player} has no legal moves. Player {opponent} wins!")
            return

        if computer[player]:
            move = get_computer_move(board, player, last_moves)
            print(f"Computer ({player}) {describe_move(move)}.")
        else:
            move = get_human_move(board, player, last_moves[player])

        apply_move(board, player, move)
        last_moves[player] = move

        winner = check_winner(board)
        if winner:
            render_board(board)
            print(f"Player {winner} wins!")
            return

        player = "O" if player == "X" else "X"

    render_board(board)
    print("Move limit reached. It's a draw!")


if __name__ == "__main__":
    main()
