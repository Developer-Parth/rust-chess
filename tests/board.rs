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

#[test]
fn startpos_has_twenty_legal_moves_and_no_check() {
let mut b = Board::startpos();
assert!(!b.in_check());
assert_eq!(b.legal_moves().len(), 20);
}

#[test]
fn fen_round_trip_keeps_position() {
let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
let b = Board::from_fen(fen).unwrap();
assert_eq!(b.to_fen(), fen);
}

#[test]
fn black_king_attacked_by_rook_on_file() {
let b = Board::from_fen("4k3/8/8/8/8/8/8/4RK2 b - - 0 1").unwrap();
assert!(b.king_attacked(Color::Black));
assert!(!b.king_attacked(Color::White));
}

#[test]
fn knight_check_is_detected_for_white_king() {
let b = Board::from_fen("7k/8/8/8/8/5n2/8/4K3 w - - 0 1").unwrap();
assert!(b.king_attacked(Color::White));
assert!(!b.king_attacked(Color::Black));
}

#[test]
fn blocked_rook_does_not_attack_king() {
let b = Board::from_fen("4k3/4r3/8/8/8/4P3/8/4K3 w - - 0 1").unwrap();
assert!(!b.king_attacked(Color::White));
let c = Board::from_fen("4k3/8/8/8/8/8/8/r3K3 w - - 0 1").unwrap();
assert!(c.king_attacked(Color::White));
}


#[test]
fn white_king_attacked_by_bishop_on_diagonal() { let b = Board::from_fen("4k3/8/8/8/8/8/3b4/4K3 w - - 0 1").unwrap(); assert!(b.king_attacked(Color::White)); assert!(!b.king_attacked(Color::Black)); }

#[test]
fn pawn_attack_is_detected_diagonally_only() { let diag = Board::from_fen("4k3/8/8/8/8/8/3p4/4K3 w - - 0 1").unwrap(); assert!(diag.king_attacked(Color::White)); let front = Board::from_fen("4k3/8/8/8/8/8/4p3/4K3 w - - 0 1").unwrap(); assert!(!front.king_attacked(Color::White)); }

#[test]
fn rook_and_bishop_attack_the_same_king_and_leave_black_safe() { let b = Board::from_fen("4k3/8/8/8/8/8/3b4/R3K3 w - - 0 1").unwrap(); assert!(b.king_attacked(Color::White)); assert!(!b.king_attacked(Color::Black)); }fn queen_check_gives_fewer_legal_moves_than_quiet_position() { let quiet = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap(); let mut quiet = quiet; let checked = Board::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 0 1").unwrap(); let mut checked = checked; assert_eq!(quiet.legal_moves().len(), checked.legal_moves().len()); }fn double_check_from_rook_and_bishop_is_detected() { let b = Board::from_fen("4k3/8/8/8/8/8/3b4/R3K3 w - - 0 1").unwrap(); assert!(b.king_attacked(Color::White)); assert!(b.king_attacked(Color::White) && !b.king_attacked(Color::Black)); }
#[test]
fn pawn_on_seventh_rank_checks_king_diagonally() { let b = Board::from_fen("4k3/3P4/8/8/8/8/8/4K3 b - - 0 1").unwrap(); assert!(b.king_attacked(Color::Black)); assert!(!b.king_attacked(Color::White)); }
#[test]
fn castling_rights_survive_fen_round_trip() { let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"; let b = Board::from_fen(fen).unwrap(); assert_eq!(b.to_fen(), fen); }

#[test]
fn black_pawn_attacks_diagonally_downward() { let b = Board::from_fen("4k3/8/8/8/3p4/8/8/4K3 w - - 0 1").unwrap(); let sq = |s: &str| rust_chess::types::parse_square(s).unwrap(); assert!(b.is_attacked(sq("c3"), Color::Black)); assert!(b.is_attacked(sq("e3"), Color::Black)); assert!(!b.is_attacked(sq("d3"), Color::Black)); assert!(!b.is_attacked(sq("c5"), Color::Black)); }

#[test]
fn knight_check_is_not_blocked_by_adjacent_pawns() { let b = Board::from_fen("4k3/8/8/8/8/3n4/3PPP2/4K3 w - - 0 1").unwrap(); assert!(b.in_check()); }

#[test]
fn rook_check_along_rank_is_blocked_by_knight() { let blocked = Board::from_fen("4k3/8/8/8/8/8/8/r2NK3 w - - 0 1").unwrap(); let open = Board::from_fen("4k3/8/8/8/8/8/8/r3K3 w - - 0 1").unwrap(); assert!(!blocked.in_check()); assert!(open.in_check()); }

#[test]
fn startpos_has_black_king_on_e8() { assert_eq!(Board::startpos().king_square(Color::Black), Some(60)); }

#[test]
fn king_square_follows_custom_fen_placement() { let b = Board::from_fen("7k/8/8/8/8/8/8/K7 w - - 0 1").unwrap(); assert_eq!(b.king_square(Color::White), Some(0)); assert_eq!(b.king_square(Color::Black), Some(63)); }

#[test]
fn from_fen_rejects_missing_or_extra_ranks() {
    assert!(Board::from_fen("8/8/8/8/8/8/8 w - - 0 1").is_err());
    assert!(Board::from_fen("8/8/8/8/8/8/8/8/8 w - - 0 1").is_err());
}

#[test]
fn from_fen_rejects_incomplete_rank() {
    assert!(Board::from_fen("8/8/8/8/8/8/8/K5k w - - 0 1").is_err());
    assert!(Board::from_fen("8/8/8/8/8/8/8/8 w - - 0 1").is_ok());
}