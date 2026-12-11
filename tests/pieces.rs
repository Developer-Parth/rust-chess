use rust_chess::board::Board;

fn from_square(fen: &str, prefix: &str) -> usize {
let mut b = Board::from_fen(fen).unwrap();
b.legal_moves().iter().filter(|m| m.to_uci().starts_with(prefix)).count()
}

#[test]
fn knight_move_counts() {
assert_eq!(from_square("4k3/8/8/8/3N4/8/8/4K3 w - - 0 1", "d4"), 8);
assert_eq!(from_square("4k3/8/8/8/8/8/8/N3K3 w - - 0 1", "a1"), 2);
assert_eq!(from_square("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1", "b1"), 3);
}

#[test]
fn sliding_piece_move_counts() {
assert_eq!(from_square("4k3/8/8/8/3B4/8/8/4K3 w - - 0 1", "d4"), 13);
assert_eq!(from_square("4k3/8/8/8/3R4/8/8/4K3 w - - 0 1", "d4"), 14);
assert_eq!(from_square("4k3/8/8/8/3Q4/8/8/4K3 w - - 0 1", "d4"), 27);
assert_eq!(from_square("4k3/8/8/8/8/8/8/R3K3 w - - 0 1", "a1"), 10);
}

#[test]
fn pawn_move_counts() {
assert_eq!(from_square("4k3/8/8/8/8/8/4P3/K7 w - - 0 1", "e2"), 2);
assert_eq!(from_square("4k3/8/8/8/8/4p3/4P3/K7 w - - 0 1", "e2"), 0);
assert_eq!(from_square("4k3/8/8/8/8/3p1p2/4P3/K7 w - - 0 1", "e2"), 4);
assert_eq!(from_square("4k3/4p3/8/8/8/8/8/K7 b - - 0 1", "e7"), 2);
assert_eq!(from_square("4k3/8/8/8/8/4P3/8/K7 w - - 0 1", "e3"), 1);
}

#[test]
fn king_move_counts() {
assert_eq!(from_square("4k3/8/8/8/8/8/8/K7 w - - 0 1", "a1"), 3);
assert_eq!(from_square("4k3/8/8/8/8/8/8/3K4 w - - 0 1", "d1"), 5);
assert_eq!(from_square("4k3/8/8/8/3K4/8/8/8 w - - 0 1", "d4"), 8);
assert_eq!(from_square("4k3/8/8/8/8/8/r7/K7 w - - 0 1", "a1"), 2);
}

#[test]
fn pinned_piece_cannot_leave_the_line() {
let fen = "4k3/8/8/8/8/8/4R3/r3K3 w - - 0 1";
assert_eq!(from_square(fen, "e2"), 0);
let pinned = "4r1k1/8/8/8/8/8/4N3/4K3 w - - 0 1";
assert_eq!(from_square(pinned, "e2"), 0);
let rook = "4r1k1/8/8/8/8/8/4R3/4K3 w - - 0 1";
assert_eq!(from_square(rook, "e2"), 6);
}

#[test]
fn knight_and_bishop_move_counts() {
assert_eq!(from_square("4k3/8/8/8/3N4/8/8/K7 w - - 0 1", "d4"), 8);
assert_eq!(from_square("4k3/8/8/8/8/8/8/N6K w - - 0 1", "a1"), 2);
assert_eq!(from_square("4k3/8/8/8/3B4/8/8/7K w - - 0 1", "d4"), 13);
}

#[test]
fn rook_and_queen_move_counts() {
assert_eq!(from_square("4k3/8/8/8/3R4/8/8/7K w - - 0 1", "d4"), 14);
assert_eq!(from_square("4k3/8/8/8/3Q4/8/8/7K w - - 0 1", "d4"), 27);
assert_eq!(from_square("4k3/8/8/8/8/8/P7/R6K w - - 0 1", "a1"), 6);
}

#[test]
fn corner_bishop_has_seven_diagonal_moves() {
assert_eq!(from_square("4k3/8/8/8/8/8/8/B6K w - - 0 1", "a1"), 7);
}

#[test]
fn queen_is_boxed_in_by_own_pawns_and_king() {
assert_eq!(from_square("4k3/8/8/8/8/8/PPPPPPPP/3Q3K w - - 0 1", "d1"), 6);
}

#[test]
fn rook_counts_capture_as_last_square_on_line() {
assert_eq!(from_square("4k3/8/8/8/8/8/7K/R3r3 w - - 0 1", "a1"), 11);
}


#[test]
fn queen_next_to_own_king_loses_the_blocked_diagonal_square() { assert_eq!(from_square("4k3/8/8/8/3Q4/8/8/K7 w - - 0 1", "d4"), 26); }

#[test]
fn king_with_both_castling_rights_has_seven_moves() { assert_eq!(from_square("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1", "e1"), 7); assert_eq!(from_square("4k3/8/8/8/8/8/8/R3K2R w - - 0 1", "e1"), 5); }

#[test]
fn black_pawn_on_seventh_has_single_and_double_push() { assert_eq!(from_square("4k3/p7/8/8/8/8/8/4K3 b - - 0 1", "a7"), 2); assert_eq!(from_square("4k3/p7/8/8/8/8/8/4K3 b - - 0 1", "a6"), 0); }
#[test]
fn pawn_on_seventh_rank_has_four_promotion_moves() { assert_eq!(from_square("4k3/1P6/8/8/8/8/8/4K3 w - - 0 1", "b7"), 4); }
#[test]
fn en_passant_capture_adds_a_pawn_move() { assert_eq!(from_square("4k3/8/8/2pP4/8/8/8/4K3 w - c6 0 1", "d5"), 2); }

#[test]
fn corner_knight_has_two_moves() { assert_eq!(from_square("4k3/8/8/8/8/8/8/N3K3 w - - 0 1", "a1"), 2); }

#[test]
fn central_knight_has_eight_moves() { assert_eq!(from_square("4k3/8/8/8/3N4/8/8/4K3 w - - 0 1", "d4"), 8); }

#[test] fn backdrop_is_light_and_translucent() { use rust_chess::pieces::{backdrop_radius, backdrop_tint}; let tint = backdrop_tint(); assert!(tint.r > 0.8 && tint.g > 0.8 && tint.b > 0.7); assert!(tint.a > 0.2 && tint.a < 0.6); assert!((backdrop_radius(60.0) - 25.2).abs() < 0.01); }
