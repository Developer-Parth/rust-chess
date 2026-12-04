use rust_chess::board::{offset, Board};
use rust_chess::types::*;

fn board(fen: &str) -> Board {
Board::from_fen(fen).unwrap()
}

#[test]
fn start_position_attacks() {
let b = Board::startpos();
assert!(b.is_attacked(20, Color::White));
assert!(!b.is_attacked(36, Color::White));
assert!(b.is_attacked(44, Color::Black));
assert!(!b.is_attacked(28, Color::Black));
}

#[test]
fn rook_attack_stops_at_blockers() {
let b = board("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
assert!(b.is_attacked(56, Color::White));
assert!(b.is_attacked(3, Color::White));
assert!(!b.is_attacked(9, Color::White));
assert!(b.is_attacked(2, Color::White));
}

#[test]
fn knight_attacks_eight_squares() {
let b = board("4k3/8/8/8/3N4/8/8/4K3 w - - 0 1");
for sq in [44u8, 42, 37, 33, 21, 17, 12, 10] {
assert!(b.is_attacked(sq, Color::White));
}
assert!(!b.is_attacked(28, Color::White));
assert!(!b.is_attacked(35, Color::White));
}

#[test]
fn pawn_attacks_diagonally_only() {
let b = board("4k3/8/8/8/8/3p4/8/4K3 w - - 0 1");
assert!(b.is_attacked(10, Color::Black));
assert!(b.is_attacked(12, Color::Black));
assert!(!b.is_attacked(11, Color::Black));
assert!(!b.king_attacked(Color::White));
}

#[test]
fn pawn_next_to_king_gives_check() {
let b = board("4k3/8/8/8/8/8/3p4/4K3 w - - 0 1");
assert!(b.king_attacked(Color::White));
assert!(b.in_check());
assert!(!b.king_attacked(Color::Black));
}

#[test]
fn piece_lookup_and_king_squares() {
let b = Board::startpos();
assert_eq!(b.piece_at(0).unwrap().to_fen_char(), 'R');
assert_eq!(b.piece_at(60).unwrap().to_fen_char(), 'k');
assert!(b.piece_at(27).is_none());
assert_eq!(b.king_square(Color::White), Some(4));
assert_eq!(b.king_square(Color::Black), Some(60));
}

#[test]
fn offset_moves_by_file_and_rank() {
assert_eq!(offset(0, 1, 1), Some(9));
assert_eq!(offset(0, -1, 0), None);
assert_eq!(offset(63, 1, 0), None);
assert_eq!(offset(63, 0, 1), None);
assert_eq!(offset(28, -1, -1), Some(19));
}

#[test]
fn rook_attacks_rank_and_file_not_diagonals() {
    let b = board("4k3/8/8/8/8/8/4R3/4K3 w - - 0 1");
    assert!(b.is_attacked(60, Color::White));
    assert!(b.is_attacked(8, Color::White));
    assert!(!b.is_attacked(19, Color::White));
}

#[test]
fn bishop_attacks_up_to_and_including_first_piece() {
    let b = board("4k3/8/8/8/8/4p3/8/2B1K3 w - - 0 1");
    assert!(b.is_attacked(11, Color::White));
    assert!(b.is_attacked(20, Color::White));
    assert!(!b.is_attacked(29, Color::White));
}

#[test]
fn knight_on_corner_attacks_two_squares() {
    let b = board("4k3/8/8/8/8/8/8/N3K3 w - - 0 1");
    assert!(b.is_attacked(10, Color::White));
    assert!(b.is_attacked(17, Color::White));
    assert!(!b.is_attacked(8, Color::White));
    assert!(!b.is_attacked(1, Color::White));
}

#[test]
fn black_pawn_attacks_diagonally_downward() {
    let b = board("4k3/8/8/8/3p4/8/8/4K3 w - - 0 1");
    assert!(b.is_attacked(18, Color::Black));
    assert!(b.is_attacked(20, Color::Black));
    assert!(!b.is_attacked(19, Color::Black));
}

#[test]
fn queen_attacks_file_and_both_diagonals() {
let b = board("4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
assert!(b.is_attacked(59, Color::White));
assert!(b.is_attacked(24, Color::White));
assert!(b.is_attacked(30, Color::White));
assert!(!b.is_attacked(20, Color::White));
assert!(!b.is_attacked(9, Color::White));
}

#[test]
fn king_covers_only_adjacent_squares() {
let b = board("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
assert!(b.is_attacked(12, Color::White));
assert!(b.is_attacked(3, Color::White));
assert!(b.is_attacked(13, Color::White));
assert!(!b.is_attacked(20, Color::White));
}

#[test]
fn white_pawn_on_d2_covers_c3_and_e3() {
let b = board("4k3/8/8/8/8/8/3P4/4K3 w - - 0 1");
assert!(b.is_attacked(18, Color::White));
assert!(b.is_attacked(20, Color::White));
assert!(!b.is_attacked(19, Color::White));
}

#[test]
fn rook_attack_stops_at_first_enemy_piece_on_file() { let b = board("4k3/8/8/8/p7/8/8/R6K w - - 0 1"); assert!(b.is_attacked(24, Color::White)); assert!(!b.is_attacked(32, Color::White)); assert!(b.is_attacked(6, Color::White)); assert!(!b.is_attacked(9, Color::White)); }