use rust_chess::board::Board;

#[test]
fn startpos_evaluates_to_zero() {
assert_eq!(Board::startpos().evaluate(), 0);
}

#[test]
fn bare_kings_evaluate_to_zero() {
let b = Board::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
assert_eq!(b.evaluate(), 0);
}

#[test]
fn extra_queen_favors_its_owner() {
let white = Board::from_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1").unwrap();
let black = Board::from_fen("3qk3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
assert!(white.evaluate() > 0);
assert!(black.evaluate() < 0);
}

#[test]
fn mirrored_positions_have_opposite_scores() {
let white = Board::from_fen("4k3/8/8/8/8/8/PP6/R3K3 w - - 0 1").unwrap();
let black = Board::from_fen("r3k3/pp6/8/8/8/8/8/4K3 w - - 0 1").unwrap();
assert_eq!(white.evaluate(), -black.evaluate());
}