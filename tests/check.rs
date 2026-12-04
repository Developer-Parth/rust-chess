use rust_chess::board::Board;

#[test]
fn startpos_is_not_check() {
let b = Board::startpos();
assert!(!b.in_check());
}

#[test]
fn fools_mate_is_checkmate() {
let mut b = Board::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
assert!(b.in_check());
assert!(b.legal_moves().is_empty());
}

#[test]
fn stalemate_has_no_moves_and_no_check() {
let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
assert!(!b.in_check());
assert!(b.legal_moves().is_empty());
}

#[test]
fn check_leaves_evasions() {
let mut b = Board::from_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
assert!(b.in_check());
assert!(!b.legal_moves().is_empty());
}