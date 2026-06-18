# Three Men's Morris

A small board game implemented three ways: Python, Rust, and a web app. It
started as plain tic-tac-toe and grew into [Three Men's
Morris](https://en.wikipedia.org/wiki/Three_men%27s_morris).

**Play it now:** https://larssg.github.io/three-mens-morris/

## Rules

- The board is a 3x3 grid and each player has 3 pieces.
- **Placement phase:** players take turns placing their 3 pieces on empty
  squares.
- **Movement phase:** once all pieces are placed, a turn means moving one of
  your pieces to an adjacent free square. On the classic board the center
  connects to every square and the diagonals run only through the center.
- A piece may **not** immediately move back to the square it just came from.
- First player to line up their 3 pieces in a row (horizontal, vertical, or
  diagonal) wins. A player with no legal move loses.

All three versions share the same rules and an unbeatable-leaning minimax AI
(alpha-beta pruned, with a positional heuristic) that can play either side.

## Versions

### Python (`tic_tac_toe.py`)

Console version, no dependencies.

```sh
python3 tic_tac_toe.py
```

It asks whether the computer should play X and/or O, then renders the board
next to a numbered reference grid each turn.

### Rust (`three_mens_morris/`)

Two binaries that share the game logic in `src/game.rs`:

- **GUI** (default) built with [egui/eframe](https://github.com/emilk/egui):
  ```sh
  cd three_mens_morris
  cargo run
  ```
  A resizable window with a clickable board, "Computer plays X/O" toggles, and
  an Easy/Medium/Hard difficulty selector (which sets the AI's search depth).

- **Console** version, equivalent to the Python one:
  ```sh
  cd three_mens_morris
  cargo run --bin console
  ```

### Web (`docs/index.html`)

A single self-contained HTML/JS file: no build step, no dependencies. It is
mobile-first (responsive board, touch targets, add-to-home-screen support) and
is deployed to GitHub Pages from the `docs/` folder.

Open `docs/index.html` directly, or visit the live site above.

## Repository layout

```
tic_tac_toe.py        Python console version
three_mens_morris/    Rust version (egui GUI + console binary)
docs/index.html       Web version (served by GitHub Pages)
```
