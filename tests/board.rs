use rust_chess::board::{offset, Board};
use rust_chess::eval::piece_value;
use rust_chess::types::*;

#[test]
fn startpos_has_kings_on_home_squares() {
let b = Board::startpos();
assert_eq!(b.king_square(Color::White), Some(4));
assert_eq!(b.king_square(Color::Black), Some(60));
assert!(!b.in_check());
}

#[test]
fn startpos_fen_roundtrips() {
let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
assert_eq!(Board::from_fen(fen).unwrap().to_fen(), fen);
assert_eq!(Board::startpos().to_fen(), fen);
}

#[test]
fn empty_board_has_no_pieces_or_kings() {
let b = Board::empty();
for sq in 0..64u8 {
assert!(b.piece_at(sq).is_none());
}
assert_eq!(b.king_square(Color::White), None);
}

#[test]
fn offset_stays_on_the_board() {
assert_eq!(offset(0, 1, 0), Some(1));
assert_eq!(offset(7, 1, 0), None);
assert_eq!(offset(0, -1, 0), None);
assert_eq!(offset(63, 0, 1), None);
assert_eq!(offset(28, 1, 1), Some(37));
}

#[test]
fn startpos_attack_maps_follow_pawn_cover() {
let b = Board::startpos();
assert!(b.is_attacked(20, Color::White));
assert!(!b.is_attacked(36, Color::White));
assert!(b.is_attacked(44, Color::Black));
}

#[test]
fn rook_on_open_file_gives_check() {
let b = Board::from_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
assert!(b.in_check());
assert!(b.king_attacked(Color::White));
assert!(!b.king_attacked(Color::Black));
}

#[test]
fn malformed_fen_is_rejected() {
assert!(Board::from_fen("not a fen").is_err());
}

#[test]
fn piece_values_are_ordered() {
assert!(piece_value(PieceKind::Queen) > piece_value(PieceKind::Rook));
assert!(piece_value(PieceKind::Rook) > piece_value(PieceKind::Bishop));
assert!(piece_value(PieceKind::Knight) > piece_value(PieceKind::Pawn));
}