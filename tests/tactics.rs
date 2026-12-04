use rust_chess::board::Board;
use rust_chess::eval::MATE;

fn board(fen: &str) -> Board {
Board::from_fen(fen).unwrap()
}

#[test]
fn search_captures_hanging_queen() {
let mut b = board("4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1");
let r = b.search(2);
assert_eq!(r.best.unwrap().to_uci(), "d1d5");
assert!(r.score > 300);
}

#[test]
fn stalemate_has_no_moves_and_no_check() {
let mut b = board("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
assert!(b.legal_moves().is_empty());
assert!(!b.in_check());
assert!(b.search(2).best.is_none());
}

#[test]
fn checkmate_has_no_moves_and_is_check() {
let mut b = board("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1");
assert!(b.legal_moves().is_empty());
assert!(b.in_check());
}

#[test]
fn mate_in_one_scores_near_mate_value() {
let mut b = board("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1");
let r = b.search(2);
assert!(r.score > MATE - 100);
}

#[test]
fn search_leaves_the_board_unchanged() {
let mut b = Board::startpos();
let before = b.to_fen();
b.search(3);
assert_eq!(b.to_fen(), before);
let mut k = board("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
let kb = k.to_fen();
k.search(3);
assert_eq!(k.to_fen(), kb);
}

#[test]
fn deeper_search_visits_more_nodes() {
let mut b = Board::startpos();
let shallow = b.search(1).nodes;
let deep = b.search(3).nodes;
assert!(deep > shallow);
}

#[test]
fn back_rank_mate_move_is_found() {
let mut b = board("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1");
let r = b.search(2);
assert_eq!(r.best.unwrap().to_uci(), "a1a8");
}

#[test]
fn hanging_queen_is_captured() {
let mut b = board("4k3/8/8/3q4/8/8/8/3QK3 w - - 0 1");
let r = b.search(2);
assert_eq!(r.best.unwrap().to_uci(), "d1d5");
}

#[test]
fn stalemate_position_is_not_check() {
let mut b = board("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
assert!(b.legal_moves().is_empty());
assert!(!b.in_check());
}

#[test]
fn white_pawn_promotes_when_search_finds_it() {
let mut b = board("7k/P7/8/8/8/8/8/K7 w - - 0 1");
let r = b.search(3);
assert!(r.best.unwrap().to_uci().starts_with("a7a8"));
}

#[test]
fn black_pawn_promotes_when_search_finds_it() {
let mut b = board("7k/8/8/8/8/8/p7/4K3 b - - 0 1");
let r = b.search(3);
assert!(r.best.unwrap().to_uci().starts_with("a2a1"));
}