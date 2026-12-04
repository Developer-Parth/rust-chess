use rust_chess::board::Board;

#[test]
fn startpos_evaluates_to_zero() {
assert_eq!(Board::startpos().evaluate(), 0);
}

#[test]
fn bare_kings_evaluate_to_zero() {

#[test] fn developed_knight_scores_above_home_knight() { let home = Board::from_fen("4k3/8/8/8/8/8/8/4KN2 w - - 0 1").unwrap(); let out = Board::from_fen("4k3/8/8/8/8/5N2/8/4K3 w - - 0 1").unwrap(); assert_eq!(home.development_bonus(), 0); assert_eq!(out.development_bonus(), 15); assert_eq!(Board::startpos().development_bonus(), 0); }

#[test] fn bishop_pair_beats_bishop_and_knight() { let pair = Board::from_fen("4k3/8/8/8/8/8/8/2B1KB2 w - - 0 1").unwrap(); let mixed = Board::from_fen("4k3/8/8/8/8/8/8/2B1KN2 w - - 0 1").unwrap(); assert_eq!(pair.bishop_pair_bonus(), 40); assert_eq!(mixed.bishop_pair_bonus(), 0); assert!(pair.evaluate() > mixed.evaluate() + 40); }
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

#[test]
fn extra_rook_beats_extra_knight() {
    let rook = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
    let knight = Board::from_fen("4k3/8/8/8/8/8/8/N3K3 w - - 0 1").unwrap();
    assert!(rook.evaluate() > knight.evaluate());
}

#[test]
fn extra_bishop_beats_extra_pawn() {
    let bishop = Board::from_fen("4k3/8/8/8/8/8/8/B3K3 w - - 0 1").unwrap();
    let pawn = Board::from_fen("4k3/8/8/8/8/8/8/P3K3 w - - 0 1").unwrap();
    assert!(bishop.evaluate() > pawn.evaluate());
}

#[test]
fn score_flips_sign_with_side_to_move() {
let w = Board::from_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1").unwrap();
let b = Board::from_fen("4k3/8/8/8/8/8/8/3QK3 b - - 0 1").unwrap();
assert_eq!(w.evaluate(), -b.evaluate());
}

#[test]
fn queen_outweighs_rook_and_bishop_pair_gap() {
let queen = Board::from_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1").unwrap();
let rook = Board::from_fen("4k3/8/8/8/8/8/8/3RK3 w - - 0 1").unwrap();
assert!(queen.evaluate() > rook.evaluate());
assert!(rook.evaluate() > 0);
}

#[test]
fn extra_pawn_favors_owner() {
let white = Board::from_fen("4k3/8/8/8/8/8/P7/4K3 w - - 0 1").unwrap();
let black = Board::from_fen("4k3/p7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
assert!(white.evaluate() > 0);
assert!(black.evaluate() < 0);
}

#[test]
fn bare_kings_score_is_exactly_zero() { assert_eq!(Board::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap().evaluate(), 0); }

#[test]
fn startpos_is_roughly_balanced() { assert!(Board::startpos().evaluate().abs() < 100); }

#[test]
fn two_rooks_beat_one_rook() { let two = Board::from_fen("4k3/8/8/8/8/8/8/R2RK3 w - - 0 1").unwrap(); let one = Board::from_fen("4k3/8/8/8/8/8/8/3RK3 w - - 0 1").unwrap(); assert!(two.evaluate() > one.evaluate()); }

#[test]
fn mirrored_material_scores_equal() { let w = Board::from_fen("4k3/8/8/8/8/8/8/3QK3 w - - 0 1").unwrap(); let b = Board::from_fen("3qk3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap(); assert_eq!(w.evaluate(), b.evaluate()); }

#[test]
fn down_a_queen_is_negative_for_mover() { let b = Board::from_fen("3qk3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(); assert!(b.evaluate() < 0); }


#[test]
fn side_to_move_flips_sign_of_same_material_score() {
let white_turn = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
let black_turn = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 b - - 0 1").unwrap();
assert!(white_turn.evaluate() > 0);
assert!(black_turn.evaluate() < 0);
}

#[test]
fn adding_a_bishop_raises_the_score() {
let rook = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
let both = Board::from_fen("4k3/8/8/8/8/8/8/R1B1K3 w - - 0 1").unwrap();
assert!(both.evaluate() > rook.evaluate());
}


#[test]
fn extra_rook_is_positive_for_its_owner() { let b = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap(); assert!(b.evaluate() > 0); }

#[test]
fn queen_beats_rook_in_plain_eval() { let q = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1").unwrap(); let r = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap(); assert!(q.evaluate() > r.evaluate()); }

#[test]
fn black_extra_rook_is_negative_for_white_to_move() { let b = Board::from_fen("r3k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(); assert!(b.evaluate() < 0); }

#[test]
fn black_extra_rook_is_positive_for_black_to_move() { let b = Board::from_fen("r3k3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap(); assert!(b.evaluate() > 0); }

#[test]
fn extra_knight_and_extra_bishop_are_both_positive() { let n = Board::from_fen("4k3/8/8/8/8/8/8/N3K3 w - - 0 1").unwrap(); let b = Board::from_fen("4k3/8/8/8/8/8/8/B3K3 w - - 0 1").unwrap(); assert!(n.evaluate() > 0); assert!(b.evaluate() > 0); }
#[test]
fn two_knights_beat_one_knight() { let two = Board::from_fen("4k3/8/8/8/8/8/8/2N1KN2 w - - 0 1").unwrap(); let one = Board::from_fen("4k3/8/8/8/8/8/8/4KN2 w - - 0 1").unwrap(); assert!(two.evaluate() > one.evaluate()); }
#[test]
fn two_bishops_beat_one_bishop() { let two = Board::from_fen("4k3/8/8/8/8/8/8/2B1KB2 w - - 0 1").unwrap(); let one = Board::from_fen("4k3/8/8/8/8/8/8/4KB2 w - - 0 1").unwrap(); assert!(two.evaluate() > one.evaluate()); }

#[test]
fn mirrored_rook_advantage_scores_equal() { let w = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap(); let b = Board::from_fen("r3k3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap(); assert_eq!(w.evaluate(), b.evaluate()); }

#[test]
fn queen_down_is_negative_for_side_to_move() { let b = Board::from_fen("4k3/8/8/8/8/8/8/3QK3 b - - 0 1").unwrap(); assert!(b.evaluate() < 0);  }