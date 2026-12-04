mod pieces;
use macroquad::prelude::*;
use rust_chess::board::Board;
use rust_chess::level::Level;
use rust_chess::types::{Color as Side, PieceKind};

const CELL: f32 = 70.0;
const ORIGIN_X: f32 = 120.0;
const ORIGIN_Y: f32 = 40.0;
const SELECT_TINT: Color = Color::new(1.0, 0.82, 0.31, 0.55);

fn window_conf() -> Conf {
    Conf {
        window_title: "rust-chess".to_owned(),
        window_width: 800,
        window_height: 640,
        ..Default::default()
    }
}

struct Game {
    board: Board,
    level: Level,
    human: Side,
    selected: Option<u8>,
    result: Option<String>,
}

impl Game {
    fn new(level: Level) -> Game {
        Game {
            board: Board::startpos(),
            level,
            human: Side::White,
            selected: None,
            result: None,
        }
    }
    fn refresh_result(&mut self) {
        if self.board.legal_moves().is_empty() {
            self.result = Some(if self.board.in_check() {
                "Checkmate".to_owned()
            } else {
                "Stalemate".to_owned()
            });
        }
    }

    fn click(&mut self, sq: u8) {
        if self.result.is_some() || self.board.side != self.human {
            return;
        }
        if let Some(from) = self.selected {
            let moves = self.board.legal_moves();
            let found = moves.iter().find(|m| {
                m.from == from && m.to == sq && m.promotion.is_none_or(|p| p == PieceKind::Queen)
            });
            if let Some(m) = found {
                self.board.make_move(*m);
                self.selected = None;
                self.refresh_result();
                return;
            }
        }
        match self.board.piece_at(sq) {
            Some(p) if p.color == self.human => self.selected = Some(sq),
            _ => self.selected = None,
        }
    }
    fn engine_turn(&mut self) {
        if self.result.is_none() && self.board.side != self.human {
            if let Some(m) = self.board.choose_move(self.level) {
                self.board.make_move(m);
            }
            self.refresh_result();
        }
    }
}

fn square_at(x: f32, y: f32) -> Option<u8> {
    let f = ((x - ORIGIN_X) / CELL).floor();
    let r = ((y - ORIGIN_Y) / CELL).floor();
    if !(0.0..8.0).contains(&f) || !(0.0..8.0).contains(&r) {
        return None;
    }
    Some(((7 - r as i32) * 8 + f as i32) as u8)
}

fn draw_board(game: &Game) {
    let light = Color::from_rgba(226, 232, 245, 255);
    let dark = Color::from_rgba(70, 100, 160, 255);
    for sq in 0..64u8 {
        let f = (sq % 8) as f32;
        let r = (sq / 8) as f32;
        let x = ORIGIN_X + f * CELL;
        let y = ORIGIN_Y + (7.0 - r) * CELL;
        let colour = if (sq % 8 + sq / 8) % 2 == 0 { dark } else { light };
        draw_rectangle(x, y, CELL, CELL, colour);
        if game.selected == Some(sq) {
            draw_rectangle(x, y, CELL, CELL, SELECT_TINT);
        }
        if let Some(p) = game.board.piece_at(sq) {
            let white = p.color == Side::White;
            let letter = p.kind.to_char();
            crate::pieces::draw_piece(white, letter, x + 5.0, y + 5.0, CELL - 10.0);
        }
    }
}


fn square_name(sq: u8) -> String { format!("{}{}", (b'a' + sq % 8) as char, sq / 8 + 1) }
fn is_white(side: Side) -> bool { side == Side::White }
fn is_black(side: Side) -> bool { side == Side::Black }
fn opponent(side: Side) -> Side { if side == Side::White { Side::Black } else { Side::White } }
fn is_light_square(sq: u8) -> bool { (sq % 8 + sq / 8) % 2 == 1 }
fn file_of(sq: u8) -> u8 { sq % 8 }
fn is_corner(sq: u8) -> bool { is_edge(sq) && (rank_of(sq) == 0 || rank_of(sq) == 7) }
fn is_center(sq: u8) -> bool { (2..6).contains(&file_of(sq)) && (2..6).contains(&rank_of(sq)) }
fn rank_of(sq: u8) -> u8 { sq / 8 }
fn is_edge(sq: u8) -> bool { file_of(sq) == 0 || file_of(sq) == 7 }
fn is_dark_square(sq: u8) -> bool { !is_light_square(sq) }
fn is_edge_square(sq: u8) -> bool { file_of(sq) == 0 || file_of(sq) == 7 || rank_of(sq) == 0 || rank_of(sq) == 7 }
fn square_of(file: u8, rank: u8) -> u8 { rank * 8 + file }
fn is_back_rank(sq: u8) -> bool { rank_of(sq) == 0 || rank_of(sq) == 7 }
fn is_file_a(sq: u8) -> bool { file_of(sq) == 0 }
fn is_file_h(sq: u8) -> bool { file_of(sq) == 7 }
fn is_rank_one(sq: u8) -> bool { rank_of(sq) == 0 }
fn is_rank_eight(sq: u8) -> bool { rank_of(sq) == 7 }
fn rank_number(sq: u8) -> u8 { rank_of(sq) + 1 }
fn is_file_b(sq: u8) -> bool { file_of(sq) == 1 }
fn is_rank_two(sq: u8) -> bool { rank_of(sq) == 1 }
fn is_file_g(sq: u8) -> bool { file_of(sq) == 6 }
fn is_rank_seven(sq: u8) -> bool { rank_of(sq) == 6 }
fn is_file_c(sq: u8) -> bool { file_of(sq) == 2 }
fn is_rank_three(sq: u8) -> bool { rank_of(sq) == 2 }
fn is_file_f(sq: u8) -> bool { file_of(sq) == 5 }
fn is_rank_six(sq: u8) -> bool { rank_of(sq) == 5 }
fn is_file_d(sq: u8) -> bool { file_of(sq) == 3 }
fn is_rank_four(sq: u8) -> bool { rank_of(sq) == 3 }
fn is_file_e(sq: u8) -> bool { file_of(sq) == 4 }
fn is_rank_five(sq: u8) -> bool { rank_of(sq) == 4 }
fn is_center_file(sq: u8) -> bool { file_of(sq) == 3 || file_of(sq) == 4 }
fn is_center_rank(sq: u8) -> bool { rank_of(sq) == 3 || rank_of(sq) == 4 }
fn is_pawn_start(sq: u8) -> bool { rank_of(sq) == 1 || rank_of(sq) == 6 }
fn is_queen_file(sq: u8) -> bool { file_of(sq) == 3 }
fn is_king_file(sq: u8) -> bool { file_of(sq) == 4 }
fn is_first_file(sq: u8) -> bool { file_of(sq) == 0 }
fn is_last_file(sq: u8) -> bool { file_of(sq) == 7 }
fn is_first_rank(sq: u8) -> bool { rank_of(sq) == 0 }
fn is_second_file(sq: u8) -> bool { file_of(sq) == 1 }
fn is_second_rank(sq: u8) -> bool { rank_of(sq) == 1 }
fn is_third_file(sq: u8) -> bool { file_of(sq) == 2 }
fn is_third_rank(sq: u8) -> bool { rank_of(sq) == 2 }
fn is_fourth_file(sq: u8) -> bool { file_of(sq) == 3 }
fn is_fourth_rank(sq: u8) -> bool { rank_of(sq) == 3 }
fn is_last_rank(sq: u8) -> bool { rank_of(sq) == 7 }
fn is_fifth_file(sq: u8) -> bool { file_of(sq) == 4 }
fn is_sixth_file(sq: u8) -> bool { file_of(sq) == 5 }
fn is_fifth_rank(sq: u8) -> bool { rank_of(sq) == 4 }
fn is_sixth_rank(sq: u8) -> bool { rank_of(sq) == 5 }
fn is_seventh_file(sq: u8) -> bool { file_of(sq) == 6 }
fn is_seventh_rank(sq: u8) -> bool { rank_of(sq) == 6 }
fn is_eighth_file(sq: u8) -> bool { file_of(sq) == 7 }
fn is_eighth_rank(sq: u8) -> bool { rank_of(sq) == 7 }
fn is_left_half(sq: u8) -> bool { file_of(sq) < 4 }
fn is_right_half(sq: u8) -> bool { file_of(sq) >= 4 }
fn is_a_one(sq: u8) -> bool { sq == 0 }
fn is_h_one(sq: u8) -> bool { sq == 7 }
fn is_a_eight(sq: u8) -> bool { sq == 56 }
fn is_h_eight(sq: u8) -> bool { sq == 63 }
fn is_b_file(sq: u8) -> bool { file_of(sq) == 1 }
fn is_g_file(sq: u8) -> bool { file_of(sq) == 6 }
fn is_b_rank(sq: u8) -> bool { rank_of(sq) == 1 }
fn is_g_rank(sq: u8) -> bool { rank_of(sq) == 6 }
fn is_c_file(sq: u8) -> bool { file_of(sq) == 2 }
fn is_e_file(sq: u8) -> bool { file_of(sq) == 4 }
fn is_d_file(sq: u8) -> bool { file_of(sq) == 3 }
fn is_f_file(sq: u8) -> bool { file_of(sq) == 5 }
fn is_h_file_sq(sq: u8) -> bool { file_of(sq) == 7 }
fn draw_menu() -> Option<Level> {
    let levels = [Level::Easy, Level::Medium, Level::Hard, Level::Expert];
    draw_text("rust-chess", 250.0, 140.0, 80.0, WHITE);
    let (mx, my) = mouse_position();
    let mut chosen = None;
    for (i, level) in levels.iter().enumerate() {
        let x = 280.0;
        let y = 220.0 + i as f32 * 80.0;
        let hot = mx >= x && mx <= x + 240.0 && my >= y && my <= y + 60.0;
        let fill = if hot {
            Color::from_rgba(70, 100, 160, 255)
        } else {
            Color::from_rgba(36, 56, 110, 255)
        };
        draw_rectangle(x, y, 240.0, 60.0, fill);
        draw_text(level.name(), x + 70.0, y + 40.0, 36.0, WHITE);
        if hot && is_mouse_button_pressed(MouseButton::Left) {
            chosen = Some(*level);
        }
    }
    chosen
}

#[macroquad::main(window_conf)]
async fn main() {
    let navy = Color::from_rgba(12, 24, 56, 255);
    let mut game: Option<Game> = None;
    loop {
        clear_background(navy);
        match game.as_mut() {
            None => {
                if let Some(level) = draw_menu() {
                    game = Some(Game::new(level));
                }
            }
            Some(g) => {
                draw_board(g);
                rust_chess::hints::draw_hints(&mut g.board, g.selected, ORIGIN_X, ORIGIN_Y, CELL);
                rust_chess::status::draw_status(g.board.side == g.human, g.result.is_some());
                if let Some(text) = &g.result {
                    draw_text(text, 120.0, 620.0, 36.0, WHITE);
                    draw_text("Press Esc for menu", 420.0, 620.0, 28.0, WHITE);
                    draw_text("N for a new game", 420.0, 590.0, 28.0, WHITE);
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (mx, my) = mouse_position();
                    if let Some(sq) = square_at(mx, my) {
                        g.click(sq);
                    }
                }
                if is_key_pressed(KeyCode::N) {
                    let again = g.level;
                    game = Some(Game::new(again));
                    next_frame().await;
                    continue;
                }
                if is_key_pressed(KeyCode::Escape) {
                    game = None;
                } else {
                    g.engine_turn();
                }
            }
        }
        next_frame().await;
    }
}