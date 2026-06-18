//! Graphical front-end for Three Men's Morris, built with egui/eframe.

use std::time::Duration;

use eframe::egui;
use three_mens_morris::game::*;

const AI_DELAY: f64 = 0.6; // seconds to pause before the computer plays

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Ongoing,
    Win(Cell),
    Draw,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    /// Minimax search depth for the computer player.
    fn depth(self) -> i32 {
        match self {
            Difficulty::Easy => 1,
            Difficulty::Medium => 4,
            Difficulty::Hard => 8,
        }
    }
}

struct App {
    board: Board,
    current: Cell,
    last_moves: [Option<Move>; 2],
    is_computer: [bool; 2],
    selected: Option<usize>,
    outcome: Outcome,
    moves_played: usize,
    ai_act_time: f64,
    difficulty: Difficulty,
}

impl App {
    fn new() -> Self {
        App {
            board: [Cell::Empty; 9],
            current: Cell::X,
            last_moves: [None, None],
            is_computer: [false, true], // human X vs computer O by default
            selected: None,
            outcome: Outcome::Ongoing,
            moves_played: 0,
            ai_act_time: 0.0,
            difficulty: Difficulty::Hard,
        }
    }

    fn reset(&mut self, now: f64) {
        let (is_computer, difficulty) = (self.is_computer, self.difficulty);
        *self = App::new();
        self.is_computer = is_computer;
        self.difficulty = difficulty;
        self.ai_act_time = now + AI_DELAY;
    }

    fn in_placement(&self) -> bool {
        count(&self.board, self.current) < 3
    }

    /// Apply a move and advance the game state.
    fn play(&mut self, mv: Move, now: f64) {
        apply_move(&mut self.board, self.current, mv);
        self.last_moves[self.current.index()] = Some(mv);
        self.moves_played += 1;
        self.selected = None;
        self.ai_act_time = now + AI_DELAY;

        if let Some(winner) = check_winner(&self.board) {
            self.outcome = Outcome::Win(winner);
            return;
        }
        if self.moves_played >= MOVE_LIMIT {
            self.outcome = Outcome::Draw;
            return;
        }

        self.current = self.current.other();
        let next = self.current;
        if generate_moves(&self.board, next, self.last_moves[next.index()]).is_empty() {
            // The player to move is stuck and loses.
            self.outcome = Outcome::Win(next.other());
        }
    }

    fn handle_click(&mut self, i: usize, legal: &[Move], now: f64) {
        if self.in_placement() {
            if self.board[i] == Cell::Empty {
                self.play(Move { from: None, to: i }, now);
            }
            return;
        }

        match self.selected {
            None => {
                if legal.iter().any(|m| m.from == Some(i)) {
                    self.selected = Some(i);
                }
            }
            Some(src) if i == src => self.selected = None,
            Some(src) => {
                if legal.iter().any(|m| m.from == Some(src) && m.to == i) {
                    self.play(
                        Move {
                            from: Some(src),
                            to: i,
                        },
                        now,
                    );
                } else if legal.iter().any(|m| m.from == Some(i)) {
                    self.selected = Some(i);
                }
            }
        }
    }

    fn status(&self) -> String {
        match self.outcome {
            Outcome::Win(w) => format!("Player {} wins!", w.symbol()),
            Outcome::Draw => "It's a draw.".to_string(),
            Outcome::Ongoing => {
                let who = if self.is_computer[self.current.index()] {
                    format!("Computer ({})", self.current.symbol())
                } else {
                    format!("Player {}", self.current.symbol())
                };
                if self.in_placement() {
                    format!("{who} to place a piece")
                } else if self.selected.is_some() {
                    format!("{who}: choose a destination")
                } else {
                    format!("{who} to move")
                }
            }
        }
    }
}

fn cell_color(cell: Cell) -> egui::Color32 {
    match cell {
        Cell::X => egui::Color32::from_rgb(80, 160, 255),
        Cell::O => egui::Color32::from_rgb(255, 120, 110),
        Cell::Empty => egui::Color32::from_gray(120),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Work around a winit/macOS bug where the native window teardown throws
        // an NSRangeException: exit directly when the user closes the window.
        if ctx.input(|i| i.viewport().close_requested()) {
            std::process::exit(0);
        }

        let now = ctx.input(|i| i.time);

        // Let the computer take its turn, after a short, visible pause.
        if self.outcome == Outcome::Ongoing && self.is_computer[self.current.index()] {
            if now >= self.ai_act_time
                && let Some(mv) = best_move(
                    &self.board,
                    self.current,
                    self.last_moves,
                    self.difficulty.depth(),
                )
            {
                self.play(mv, now);
            }
            ctx.request_repaint_after(Duration::from_millis(80));
        }

        let human_turn =
            self.outcome == Outcome::Ongoing && !self.is_computer[self.current.index()];
        let legal = if human_turn {
            generate_moves(
                &self.board,
                self.current,
                self.last_moves[self.current.index()],
            )
        } else {
            Vec::new()
        };
        let destinations: Vec<usize> = match self.selected {
            Some(src) => legal
                .iter()
                .filter(|m| m.from == Some(src))
                .map(|m| m.to)
                .collect(),
            None => Vec::new(),
        };
        let win_cells = match self.outcome {
            Outcome::Win(_) => winning_line(&self.board),
            _ => None,
        };

        ui.vertical_centered(|ui| {
            ui.heading("Three Men's Morris");
            ui.add_space(4.0);

            ui.horizontal(|ui| {
                ui.label("Computer plays:");
                ui.checkbox(&mut self.is_computer[0], "X");
                ui.checkbox(&mut self.is_computer[1], "O");
                if ui.button("New game").clicked() {
                    self.reset(now);
                }
            });

            ui.horizontal(|ui| {
                ui.label("Difficulty:");
                ui.selectable_value(&mut self.difficulty, Difficulty::Easy, "Easy");
                ui.selectable_value(&mut self.difficulty, Difficulty::Medium, "Medium");
                ui.selectable_value(&mut self.difficulty, Difficulty::Hard, "Hard");
            });

            ui.add_space(6.0);
            ui.label(self.status());
            ui.add_space(8.0);

            // Size the board to fill the remaining window, keeping it square.
            let spacing = 6.0_f32;
            let reserved_bottom = 44.0_f32; // room for the help text below
            let avail = ui.available_size();
            let side = avail.x.min(avail.y - reserved_bottom).max(120.0);
            let cell_size = ((side - spacing * 2.0) / 3.0).max(28.0);
            let piece_font = cell_size * 0.5;
            let number_font = (cell_size * 0.22).max(10.0);

            egui::Grid::new("board")
                .spacing([spacing, spacing])
                .show(ui, |ui| {
                    for row in 0..3 {
                        for col in 0..3 {
                            let i = row * 3 + col;
                            let cell = self.board[i];

                            let (label, text_size) = if cell == Cell::Empty {
                                ((i + 1).to_string(), number_font)
                            } else {
                                (cell.symbol().to_string(), piece_font)
                            };
                            let text = egui::RichText::new(label)
                                .size(text_size)
                                .strong()
                                .color(cell_color(cell));

                            let fill = if win_cells.is_some_and(|line| line.contains(&i)) {
                                egui::Color32::from_rgb(70, 130, 70)
                            } else if self.selected == Some(i) {
                                egui::Color32::from_rgb(150, 130, 40)
                            } else if destinations.contains(&i) {
                                egui::Color32::from_rgb(60, 100, 60)
                            } else {
                                egui::Color32::from_gray(45)
                            };

                            let button = egui::Button::new(text).fill(fill);
                            if ui.add_sized([cell_size, cell_size], button).clicked() && human_turn
                            {
                                self.handle_click(i, &legal, now);
                            }
                        }
                        ui.end_row();
                    }
                });

            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "Place 3 pieces, then move one to an adjacent free square \
                         each turn. You can't undo your last move.",
                )
                .small()
                .weak(),
            );
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([360.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Three Men's Morris",
        options,
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}
