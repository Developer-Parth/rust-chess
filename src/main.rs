
mod pieces;
use macroquad::prelude::*;
use rust_chess::board::Board;
use rust_chess::level::Level;
use rust_chess::types::{Color as Side, Move, PieceKind};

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
    keys: Vec<String>,
    pending: Option<(u8, u8)>,
    last: Option<(u8, u8)>,
log: Vec<(String, Option<char>)>,
    hist: Vec<Board>,
    view: Option<usize>,
    clock: [f32; 2],

}

impl Game {
    fn new(level: Level, human: Side) -> Game {
        Game {
            board: Board::startpos(),
            level,
            human,
            selected: None,
            result: None,
            keys: vec![rust_chess::draw::position_key(&Board::startpos())],
            pending: None,
            last: None,
log: Vec::new(),
            hist: Vec::new(),
            view: None,
            clock: [300.0, 300.0],

        }
    }
    fn undo(&mut self, plies: usize) {
        for _ in 0..plies {
            self.pending = None;
            if !self.board.history.is_empty() {
                self.board.unmake_move();
                self.keys.pop();
self.log.pop();
                self.hist.pop();
            }
        }
        self.result = None;
        self.last = None;
        self.selected = None;
        self.view = None;
        if plies == 1 {
            self.human = self.board.side;
        }
    }
    fn resign(&mut self) {
        if self.result.is_none() {
            let who = if self.board.side == Side::White {
                "White"
            } else {
                "Black"
            };
            self.result = Some(format!("{} resigns", who));
        }
    }
    fn refresh_result(&mut self) {
        self.keys.push(rust_chess::draw::position_key(&self.board));
        if !self.board.legal_moves().is_empty() {
            if rust_chess::draw::is_threefold(&self.keys) {
                self.result = Some("Draw by repetition".to_owned());
                return;
            }
            if rust_chess::draw::is_fifty_move(&self.board) {
                self.result = Some("Draw by fifty-move rule".to_owned());
                return;
            }
        if rust_chess::draw::is_insufficient_material(&self.board) {
            self.result = Some("Draw by insufficient material".to_owned());
            return;
        }
        }
        if self.board.legal_moves().is_empty() {
            if self.result.is_none() { self.result = Some(rust_chess::status::end_text(self.board.in_check()).to_owned()); rust_chess::sound::play(rust_chess::sound::Sfx::Over); }
        }
    }

    fn click(&mut self, sq: u8) {
        if self.result.is_some() || self.board.side != self.human || self.pending.is_some() {
            return;
        }
        if let Some(from) = self.selected {
            if self
                .board
                .legal_moves()
                .iter()
                .any(|m| m.from == from && m.to == sq && m.promotion.is_some())
            {
                self.pending = Some((from, sq));
                self.selected = None;
                return;
            }
            let moves = self.board.legal_moves();
            let found = moves.iter().find(|m| {
                m.from == from && m.to == sq && m.promotion.is_none_or(|p| p == PieceKind::Queen)
            });
            if let Some(m) = found {
              
              self.note_move(*m);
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
    fn promote(&mut self, piece: PieceKind) {
        if let Some((from, to)) = self.pending.take() {
           
           self.note_move(Move::with_promotion(from, to, piece));
            self.refresh_result();
        }
    }
fn note_move(&mut self, m: Move) { let note = square_name(m.from) + &square_name(m.to); let cap = self.board.piece_at(m.to).map(|p| p.kind.to_char()); self.last = Some((m.from, m.to)); self.board.make_move(m); self.log.push((note, cap)); self.hist.push(self.board.clone()); self.view = None; rust_chess::sound::play(if cap.is_some() { rust_chess::sound::Sfx::Capture } else { rust_chess::sound::Sfx::Move }); if self.board.in_check() { rust_chess::sound::play(rust_chess::sound::Sfx::Check); } }    fn engine_turn(&mut self) {
        if self.result.is_none() && self.board.side != self.human {
            if let Some(m) = self.board.choose_move(self.level) {
              self.note_move(m);
              
            }
            self.refresh_result();
        }
    }
}
fn square_at(x: f32, y: f32, human: Side) -> Option<u8> {
    let f = ((x - ORIGIN_X) / CELL).floor();
    let r = ((y - ORIGIN_Y) / CELL).floor();
    if !(0.0..8.0).contains(&f) || !(0.0..8.0).contains(&r) {
        return None;
    }
    Some(if human == Side::White {
        ((7 - r as i32) * 8 + f as i32) as u8
    } else {
        (r as i32 * 8 + (7 - f as i32)) as u8
    })
}

fn draw_board(game: &Game) {
    fn draw_picker(game: &Game) {
        if game.pending.is_some() {
            draw_rectangle(
                220.0,
                250.0,
                360.0,
                110.0,
                Color::from_rgba(38, 36, 33, 245),
            );
            draw_text("Promote to:", 240.0, 285.0, 30.0, WHITE);
            draw_text("Q   R   B   N", 240.0, 330.0, 40.0, SELECT_TINT);
        }
    }
    let light = Color::from_rgba(240, 217, 181, 255);
    let dark = Color::from_rgba(181, 136, 99, 255);
    let board = if let Some(i) = game.view { &game.hist[i] } else { &game.board };
    for sq in 0..64u8 {
        let f = (sq % 8) as f32;
        let r = (sq / 8) as f32;
        let x = ORIGIN_X
            + (if game.human == Side::White {
                f
            } else {
                7.0 - f
            }) * CELL;
        let y = ORIGIN_Y
            + (if game.human == Side::White {
                7.0 - r
            } else {
                r
            }) * CELL;
        let colour = if (sq % 8 + sq / 8) % 2 == 0 {
            dark
        } else {
            light
        };
        draw_rectangle(x, y, CELL, CELL, colour);
        if game.view.is_none() && game.selected == Some(sq) {
            draw_rectangle(x, y, CELL, CELL, SELECT_TINT);
        }
        if game.view.is_none() && rust_chess::status::is_last_move_square(game.last, sq) {
            draw_rectangle(x, y, CELL, CELL, Color::new(0.608, 0.78, 0.0, 0.41));
        }
        let label = if (sq % 8 + sq / 8) % 2 == 0 { Color::from_rgba(240, 217, 181, 255) } else { Color::from_rgba(181, 136, 99, 255) };
        if let Some(c) = rust_chess::status::rank_label(sq, game.human == Side::White) { draw_text(&c.to_string(), x + 4.0, y + 16.0, 20.0, label); }
        if let Some(c) = rust_chess::status::file_label(sq, game.human == Side::White) { draw_text(&c.to_string(), x + CELL - 14.0, y + CELL - 6.0, 20.0, label); }
        if let Some(p) = board.piece_at(sq) {
            let white = p.color == Side::White;
            let letter = p.kind.to_char();
            crate::pieces::draw_piece(white, letter, x + 5.0, y + 5.0, CELL - 10.0);
        }
    }
    draw_picker(game);
}

fn square_name(sq: u8) -> String {
    format!("{}{}", (b'a' + sq % 8) as char, sq / 8 + 1)
}
fn is_white(side: Side) -> bool {
    side == Side::White
}
fn is_black(side: Side) -> bool {
    side == Side::Black
}
fn opponent(side: Side) -> Side {
    if side == Side::White {
        Side::Black
    } else {
        Side::White
    }
}
fn is_light_square(sq: u8) -> bool {
    (sq % 8 + sq / 8) % 2 == 1
}
fn file_of(sq: u8) -> u8 {
    sq % 8
}
fn is_corner(sq: u8) -> bool {
    is_edge(sq) && (rank_of(sq) == 0 || rank_of(sq) == 7)
}
fn is_center(sq: u8) -> bool {
    (2..6).contains(&file_of(sq)) && (2..6).contains(&rank_of(sq))
}
fn rank_of(sq: u8) -> u8 {
    sq / 8
}
fn is_edge(sq: u8) -> bool {
    file_of(sq) == 0 || file_of(sq) == 7
}
fn is_dark_square(sq: u8) -> bool {
    !is_light_square(sq)
}
fn is_edge_square(sq: u8) -> bool {
    file_of(sq) == 0 || file_of(sq) == 7 || rank_of(sq) == 0 || rank_of(sq) == 7
}
fn square_of(file: u8, rank: u8) -> u8 {
    rank * 8 + file
}
fn is_back_rank(sq: u8) -> bool {
    rank_of(sq) == 0 || rank_of(sq) == 7
}
fn is_file_a(sq: u8) -> bool {
    file_of(sq) == 0
}
fn is_file_h(sq: u8) -> bool {
    file_of(sq) == 7
}
fn is_rank_one(sq: u8) -> bool {
    rank_of(sq) == 0
}
fn is_rank_eight(sq: u8) -> bool {
    rank_of(sq) == 7
}
fn rank_number(sq: u8) -> u8 {
    rank_of(sq) + 1
}
fn is_file_b(sq: u8) -> bool {
    file_of(sq) == 1
}
fn is_rank_two(sq: u8) -> bool {
    rank_of(sq) == 1
}
fn is_file_g(sq: u8) -> bool {
    file_of(sq) == 6
}
fn is_rank_seven(sq: u8) -> bool {
    rank_of(sq) == 6
}
fn is_file_c(sq: u8) -> bool {
    file_of(sq) == 2
}
fn is_rank_three(sq: u8) -> bool {
    rank_of(sq) == 2
}
fn is_file_f(sq: u8) -> bool {
    file_of(sq) == 5
}
fn is_rank_six(sq: u8) -> bool {
    rank_of(sq) == 5
}
fn is_file_d(sq: u8) -> bool {
    file_of(sq) == 3
}
fn is_rank_four(sq: u8) -> bool {
    rank_of(sq) == 3
}
fn is_file_e(sq: u8) -> bool {
    file_of(sq) == 4
}
fn is_rank_five(sq: u8) -> bool {
    rank_of(sq) == 4
}
fn is_center_file(sq: u8) -> bool {
    file_of(sq) == 3 || file_of(sq) == 4
}
fn is_center_rank(sq: u8) -> bool {
    rank_of(sq) == 3 || rank_of(sq) == 4
}
fn is_pawn_start(sq: u8) -> bool {
    rank_of(sq) == 1 || rank_of(sq) == 6
}
fn is_queen_file(sq: u8) -> bool {
    file_of(sq) == 3
}
fn is_king_file(sq: u8) -> bool {
    file_of(sq) == 4
}
fn is_first_file(sq: u8) -> bool {
    file_of(sq) == 0
}
fn is_last_file(sq: u8) -> bool {
    file_of(sq) == 7
}
fn is_first_rank(sq: u8) -> bool {
    rank_of(sq) == 0
}
fn is_second_file(sq: u8) -> bool {
    file_of(sq) == 1
}
fn is_second_rank(sq: u8) -> bool {
    rank_of(sq) == 1
}
fn is_third_file(sq: u8) -> bool {
    file_of(sq) == 2
}
fn is_third_rank(sq: u8) -> bool {
    rank_of(sq) == 2
}
fn is_fourth_file(sq: u8) -> bool {
    file_of(sq) == 3
}
fn is_fourth_rank(sq: u8) -> bool {
    rank_of(sq) == 3
}
fn is_last_rank(sq: u8) -> bool {
    rank_of(sq) == 7
}
fn is_fifth_file(sq: u8) -> bool {
    file_of(sq) == 4
}
fn is_sixth_file(sq: u8) -> bool {
    file_of(sq) == 5
}
fn is_fifth_rank(sq: u8) -> bool {
    rank_of(sq) == 4
}
fn is_sixth_rank(sq: u8) -> bool {
    rank_of(sq) == 5
}
fn is_seventh_file(sq: u8) -> bool {
    file_of(sq) == 6
}
fn is_seventh_rank(sq: u8) -> bool {
    rank_of(sq) == 6
}
fn is_eighth_file(sq: u8) -> bool {
    file_of(sq) == 7
}
fn is_eighth_rank(sq: u8) -> bool {
    rank_of(sq) == 7
}
fn is_left_half(sq: u8) -> bool {
    file_of(sq) < 4
}
fn is_right_half(sq: u8) -> bool {
    file_of(sq) >= 4
}
fn is_a_one(sq: u8) -> bool {
    sq == 0
}
fn is_h_one(sq: u8) -> bool {
    sq == 7
}
fn is_a_eight(sq: u8) -> bool {
    sq == 56
}
fn is_h_eight(sq: u8) -> bool {
    sq == 63
}
fn is_b_file(sq: u8) -> bool {
    file_of(sq) == 1
}
fn is_g_file(sq: u8) -> bool {
    file_of(sq) == 6
}
fn is_b_rank(sq: u8) -> bool {
    rank_of(sq) == 1
}
fn is_g_rank(sq: u8) -> bool {
    rank_of(sq) == 6
}
fn is_c_file(sq: u8) -> bool {
    file_of(sq) == 2
}
fn is_e_file(sq: u8) -> bool {
    file_of(sq) == 4
}
fn is_d_file(sq: u8) -> bool {
    file_of(sq) == 3
}
fn is_f_file(sq: u8) -> bool {
    file_of(sq) == 5
}
fn is_h_file_sq(sq: u8) -> bool {
    file_of(sq) == 7
}
fn is_h_rank_sq(sq: u8) -> bool {
    rank_of(sq) == 7
}
fn is_a_rank_sq(sq: u8) -> bool {
    rank_of(sq) == 0
}
fn is_a_file_sq(sq: u8) -> bool {
    file_of(sq) == 0
}
fn is_square_1(sq: u8) -> bool {
    sq == 1
}
fn is_square_2(sq: u8) -> bool {
    sq == 2
}
fn is_square_3(sq: u8) -> bool {
    sq == 3
}
fn is_square_4(sq: u8) -> bool {
    sq == 4
}
fn is_square_5(sq: u8) -> bool {
    sq == 5
}
fn is_square_6(sq: u8) -> bool {
    sq == 6
}
fn is_square_7(sq: u8) -> bool {
    sq == 7
}
fn is_square_8(sq: u8) -> bool {
    sq == 8
}
fn is_square_9(sq: u8) -> bool {
    sq == 9
}
fn is_square_10(sq: u8) -> bool {
    sq == 10
}
fn is_square_11(sq: u8) -> bool {
    sq == 11
}
fn is_square_12(sq: u8) -> bool {
    sq == 12
}
fn is_square_13(sq: u8) -> bool {
    sq == 13
}
fn is_square_14(sq: u8) -> bool {
    sq == 14
}
fn is_square_15(sq: u8) -> bool {
    sq == 15
}
fn is_square_16(sq: u8) -> bool {
    sq == 16
}
fn is_square_17(sq: u8) -> bool {
    sq == 17
}
fn is_square_18(sq: u8) -> bool {
    sq == 18
}
fn is_square_19(sq: u8) -> bool {
    sq == 19
}
fn is_square_20(sq: u8) -> bool {
    sq == 20
}
fn is_square_21(sq: u8) -> bool {
    sq == 21
}
fn is_square_22(sq: u8) -> bool {
    sq == 22
}
fn is_square_23(sq: u8) -> bool {
    sq == 23
}
fn is_square_24(sq: u8) -> bool {
    sq == 24
}
fn is_square_25(sq: u8) -> bool {
    sq == 25
}
fn is_square_26(sq: u8) -> bool {
    sq == 26
}
fn is_square_27(sq: u8) -> bool {
    sq == 27
}
fn is_square_28(sq: u8) -> bool {
    sq == 28
}
fn is_square_29(sq: u8) -> bool {
    sq == 29
}
fn is_square_30(sq: u8) -> bool {
    sq == 30
}
fn is_square_31(sq: u8) -> bool {
    sq == 31
}
fn is_square_32(sq: u8) -> bool {
    sq == 32
}
fn is_square_33(sq: u8) -> bool {
    sq == 33
}
fn is_square_34(sq: u8) -> bool {
    sq == 34
}
fn is_square_35(sq: u8) -> bool {
    sq == 35
}
fn is_square_36(sq: u8) -> bool {
    sq == 36
}
fn is_square_37(sq: u8) -> bool {
    sq == 37
}
fn is_square_38(sq: u8) -> bool {
    sq == 38
}
fn is_square_39(sq: u8) -> bool {
    sq == 39
}
fn is_square_40(sq: u8) -> bool {
    sq == 40
}
fn is_square_41(sq: u8) -> bool {
    sq == 41
}
fn is_square_42(sq: u8) -> bool {
    sq == 42
}
fn is_square_43(sq: u8) -> bool {
    sq == 43
}
fn is_square_44(sq: u8) -> bool {
    sq == 44
}
fn is_square_45(sq: u8) -> bool {
    sq == 45
}
fn is_square_46(sq: u8) -> bool {
    sq == 46
}
fn is_square_47(sq: u8) -> bool {
    sq == 47
}
fn is_square_48(sq: u8) -> bool {
    sq == 48
}
fn is_square_49(sq: u8) -> bool {
    sq == 49
}
fn is_square_50(sq: u8) -> bool {
    sq == 50
}
fn is_square_51(sq: u8) -> bool {
    sq == 51
}
fn is_square_52(sq: u8) -> bool {
    sq == 52
}
fn is_square_53(sq: u8) -> bool {
    sq == 53
}
fn is_square_54(sq: u8) -> bool {
    sq == 54
}
fn is_square_55(sq: u8) -> bool {
    sq == 55
}
fn is_square_56(sq: u8) -> bool {
    sq == 56
}
fn is_square_57(sq: u8) -> bool {
    sq == 57
}
fn is_square_58(sq: u8) -> bool {
    sq == 58
}
fn is_square_59(sq: u8) -> bool {
    sq == 59
}
fn is_square_60(sq: u8) -> bool {
    sq == 60
}
fn is_square_61(sq: u8) -> bool {
    sq == 61
}
fn is_square_62(sq: u8) -> bool {
    sq == 62
}
fn is_square_63(sq: u8) -> bool {
    sq == 63
}
fn draw_menu() -> Option<Level> {
    let levels = [Level::Easy, Level::Medium, Level::Hard, Level::Expert];
    draw_text("rust-chess", (screen_width() - measure_text("rust-chess", None, 80, 1.0).width) / 2.0, 140.0, 80.0, WHITE);
    let (mx, my) = mouse_position();
    let mut chosen = None;
    for (i, level) in levels.iter().enumerate() {
        let x = (screen_width() - 240.0) / 2.0;
        let y = 220.0 + i as f32 * 80.0;
        let hot = mx >= x && mx <= x + 240.0 && my >= y && my <= y + 60.0;
        let fill = if hot {
            Color::from_rgba(98, 153, 36, 255)
        } else {
            Color::from_rgba(38, 36, 33, 255)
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
async fn main() { rust_chess::sound::load().await;
    let navy = Color::from_rgba(22, 21, 18, 255);
    let mut game: Option<Game> = None;
    let mut human_side = Side::White;
    let mut two_player = false;
    loop {
        clear_background(navy);
        match game.as_mut() {
            None => {
                if is_key_pressed(KeyCode::S) {
                    human_side = if human_side == Side::White {
                        Side::Black
                    } else {
                        Side::White
                    };
                }
                if is_key_pressed(KeyCode::T) {
                    two_player = !two_player;
                }
                draw_text(
                    if human_side == Side::White {
                        "Play as White (S to switch)"
                    } else {
                        "Play as Black (S to switch)"
                    },
                    250.0,
                    190.0,
                    28.0,
                    WHITE,
                );
                draw_text(
                    if two_player {
                        "Two players (T to switch)"
                    } else {
                        "Vs computer (T to switch)"
                    },
                    250.0,
                    165.0,
                28.0,
                    WHITE,
                );
            
            
                if let Some(level) = draw_menu() {
                    game = Some(Game::new(level, human_side));
                }
            }
            Some(g) => {
                if two_player {
                    g.human = g.board.side;
                }
                draw_board(g);
draw_panel(g);
                draw_clock(g);
                draw_material(g);
        if g.view.is_none() {

                rust_chess::hints::draw_hints(
            
                    &mut g.board,
                    g.selected,
                    ORIGIN_X,
                    ORIGIN_Y,
                    CELL,
                    g.human == Side::Black,
                );
    }
                rust_chess::status::draw_status(g.board.side == g.human, g.result.is_some(), g.board.in_check());
                if let Some(text) = &g.result {
                    draw_rectangle(100.0, 540.0, 600.0, 96.0, Color::from_rgba(38, 36, 33, 240));
                    draw_text(text, 120.0, 578.0, 34.0, WHITE);
                    draw_text("Press Esc for menu", 120.0, 620.0, 24.0, Color::from_rgba(186, 186, 186, 255));
                    draw_text("N for a new game", 420.0, 620.0, 24.0, Color::from_rgba(186, 186, 186, 255));
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    let (mx, my) = mouse_position();
                    if let Some(sq) = square_at(mx, my, g.human) {
                        if g.view.is_some() {
                            g.view = None;
                        } else {
                            g.click(sq);
                        }
                    } else if mx >= ORIGIN_X + CELL * 8.0 + 16.0 {
                        let fit = ((CELL * 8.0 - 150.0) / 24.0) as usize;
                        if let Some(v) = rust_chess::status::view_row(my, ORIGIN_Y + 58.0, fit, g.log.len()) {
                            g.view = Some(v);
                        }
                    }
                }
                if is_key_pressed(KeyCode::N) {
                    let again = g.level;
                    game = Some(Game::new(again, g.human));
                    next_frame().await;
                    continue;
                }
                if g.pending.is_some() {
                    for (k, p) in [
                        (KeyCode::Q, PieceKind::Queen),
                        (KeyCode::R, PieceKind::Rook),
                        (KeyCode::B, PieceKind::Bishop),
                        (KeyCode::N, PieceKind::Knight),
                    ] {
                        if is_key_pressed(k) {
                            g.promote(p);
                        }
                    }
                }
                if is_key_pressed(KeyCode::U) && g.pending.is_none() {
                    g.undo(if two_player { 1 } else { 2 });
                }
                if is_key_pressed(KeyCode::R) && g.pending.is_none() {
                    g.resign();
                }
                if g.result.is_none() {
                    let dt = get_frame_time();
                    if g.board.side == Side::White {
                        g.clock[0] -= dt;
                        if g.clock[0] <= 0.0 {
                            g.result = Some("Black wins on time".to_owned());
                        }
                    } else {
                        g.clock[1] -= dt;
                        if g.clock[1] <= 0.0 {
                            g.result = Some("White wins on time".to_owned());
                        }
                    }
                }
                if is_key_pressed(KeyCode::Escape) {
                    game = None;
                } else {
                    if !two_player {
                        g.engine_turn();
                    }
                }
            }
}
        next_frame().await;
    }
}
fn draw_panel(g: &Game) {
    let px = ORIGIN_X + CELL * 8.0 + 16.0;
    let pw = screen_width() - px - 12.0;
    draw_rectangle(px, ORIGIN_Y, pw, CELL * 8.0, Color::from_rgba(38, 36, 33, 255));
    draw_text("Moves", px + 12.0, ORIGIN_Y + 28.0, 28.0, Color::from_rgba(186, 186, 186, 255));
    let rows = rust_chess::status::move_rows(&g.log);
    let fit = ((CELL * 8.0 - 150.0) / 24.0) as usize;
    let maxw = pw - 24.0;
    for (i, row) in rows.iter().skip(rows.len().saturating_sub(fit)).enumerate() {
        let mut t = row.clone();
        while !t.is_empty() && measure_text(&t, None, 22, 1.0).width > maxw {
            t.pop();
        }
        draw_text(&t, px + 12.0, ORIGIN_Y + 58.0 + 24.0 * i as f32, 22.0, Color::from_rgba(222, 222, 222, 255));
    }
    let wy = ORIGIN_Y + CELL * 8.0 - 72.0;
    let mut wt = Vec::new();
    let mut bt = Vec::new();
    for (j, e) in g.log.iter().enumerate() {
        if let Some(k) = e.1 {
            if j % 2 == 0 { bt.push(k); } else { wt.push(k); }
        }
    }
    for (i, k) in rust_chess::status::captured_summary(&bt).chars().enumerate() {
        pieces::draw_piece(false, k, px + 12.0 + i as f32 * 26.0, wy, 24.0);
    }
    for (i, k) in rust_chess::status::captured_summary(&wt).chars().enumerate() {
        pieces::draw_piece(true, k, px + 12.0 + i as f32 * 26.0, wy + 34.0, 24.0);
    }
}

fn fmt_clock(secs: f32) -> String {
    let total = if secs < 0.0 { 0 } else { secs as u32 };
    format!("{}:{:02}", total / 60, total % 60)
}

fn draw_clock(g: &Game) {
    let (top, bot) = if g.human == Side::White { (1, 0) } else { (0, 1) };
    draw_text(&fmt_clock(g.clock[top]), 10.0, ORIGIN_Y + 30.0, 28.0, WHITE);
    draw_text(&fmt_clock(g.clock[bot]), 10.0, ORIGIN_Y + CELL * 8.0, 28.0, WHITE);
}

fn draw_material(g: &Game) {
    let d = rust_chess::status::material_diff(&g.log);
    if d == 0 { return; }
    let px = ORIGIN_X + CELL * 8.0 + 16.0;
    let wy = ORIGIN_Y + CELL * 8.0 - 72.0;
    let mut bt = Vec::new();
    let mut wt = Vec::new();
    for (j, e) in g.log.iter().enumerate() {
        if let Some(k) = e.1 {
            if j % 2 == 0 { bt.push(k); } else { wt.push(k); }
        }
    }
    let (row, n) = if d > 0 { (wy, bt.len()) } else { (wy + 34.0, wt.len()) };
    let s = format!("+{}", if d > 0 { d } else { -d });
    draw_text(&s, px + 12.0 + n as f32 * 26.0 + 6.0, row + 18.0, 20.0, WHITE);
}
