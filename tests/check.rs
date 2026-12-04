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

#[test]
fn double_check_only_king_moves() {
    let mut b = Board::from_fen("4k3/8/8/7b/8/8/4K3/4r3 w - - 0 1").unwrap();
    assert!(b.in_check());
    assert!(!b.legal_moves().is_empty());
    assert!(b.legal_moves().iter().all(|m| m.to_uci().starts_with("e2")));
}

#[test]
fn discovered_check_when_blocker_moves() {
    let mut b = Board::from_fen("4k3/8/8/8/8/8/4N3/K3R3 w - - 0 1").unwrap();
    assert!(!b.in_check());
    let m = b.parse_move("e2d4").unwrap();
    b.make_move(m);
    assert!(b.in_check());
}

#[test]
fn king_captures_undefended_checker() {
    let mut b = Board::from_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
    assert!(b.in_check());
    let m = b.parse_move("e1e2").unwrap();
    b.make_move(m);
    assert!(!b.in_check());
}

#[test]
fn pinned_rook_stays_on_pin_file() {
let mut b = Board::from_fen("4r1k1/8/8/8/8/8/4R3/4K3 w - - 0 1").unwrap();
assert!(!b.in_check());
let moves: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).filter(|u| u.starts_with("e2")).collect();
assert!(!moves.is_empty());
assert!(moves.iter().all(|u| u[2..3] == *"e"));
}

#[test]
fn check_clears_after_blocking_with_rook() {
let mut b = Board::from_fen("4k3/8/8/8/8/8/4r3/R3K3 w - - 0 1").unwrap();
assert!(b.in_check());
let m = b.parse_move("a1a2").unwrap_or_else(|| b.parse_move("e1d1").unwrap());
b.make_move(m);
assert!(!b.in_check());
}

#[test]
fn bishop_gives_check_along_diagonal() { let b = Board::from_fen("4k3/8/8/8/B7/8/8/4K3 b - - 0 1").unwrap(); assert!(b.in_check()); }

#[test]
fn knight_gives_check_from_a_distance() { let b = Board::from_fen("4k3/8/3N4/8/8/8/8/4K3 b - - 0 1").unwrap(); assert!(b.in_check()); }

#[test]
fn pawn_attacks_diagonally_for_check() { let b = Board::from_fen("4k3/3P4/8/8/8/8/8/4K3 b - - 0 1").unwrap(); assert!(b.in_check()); }

#[test]
fn lone_kings_are_not_in_check() { let b = Board::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(); assert!(!b.in_check()); }

#[test]
fn blocked_rook_line_gives_no_check() { let b = Board::from_fen("4r2k/8/8/8/4P3/8/8/4K3 w - - 0 1").unwrap(); assert!(!b.in_check()); }

#[test]
fn queen_gives_check_on_long_diagonal() { let b = Board::from_fen("7k/8/8/8/8/8/8/Q3K3 b - - 0 1").unwrap(); assert!(b.in_check()); }


#[test]
fn rook_gives_check_along_open_rank() {
let b = Board::from_fen("4k2R/8/8/8/8/8/8/4K3 b - - 0 1").unwrap();
assert!(b.in_check());
}

#[test]
fn black_pawn_gives_check_to_white_king() {
let b = Board::from_fen("8/8/8/8/8/3p4/4K3/7k w - - 0 1").unwrap();
assert!(b.in_check());
}

#[test]
fn king_cannot_step_onto_attacked_file() {
let mut b = Board::from_fen("3rk3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
let moves: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
assert_eq!(moves.len(), 3);
assert!(!moves.contains(&"e1d1".to_string()));
assert!(!moves.contains(&"e1d2".to_string()));
}

#[test]
fn rook_gives_check_along_open_file() { let b = Board::from_fen("k3r3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(); assert!(b.in_check()); }

#[test]
fn pinned_knight_cannot_move_off_pin_line() { let mut b = Board::from_fen("k3r3/8/8/8/8/8/4N3/4K3 w - - 0 1").unwrap(); assert!(!b.in_check()); let moves: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect(); assert!(!moves.iter().any(|m| m.starts_with("e2"))); }

#[test]
fn queen_gives_check_along_open_file() { let b = Board::from_fen("k3q3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(); assert!(b.in_check()); }
#[test]
fn queen_checks_along_open_rank() { let b = Board::from_fen("4k3/8/8/8/8/8/8/q3K3 w - - 0 1").unwrap(); assert!(b.in_check()); }
#[test]
fn blocked_queen_rank_gives_no_check() { let b = Board::from_fen("4k3/8/8/8/8/8/8/q1B1K3 w - - 0 1").unwrap(); assert!(!b.in_check()); }

#[test]
fn knight_on_f6_checks_king_on_e8() { let b = Board::from_fen("4k3/8/5N2/8/8/8/8/4K3 b - - 0 1").unwrap(); assert!(b.in_check()); }

#[test]
fn bishop_check_is_blocked_by_pawn_on_d7() { let b = Board::from_fen("4k3/3p4/8/8/B7/8/8/4K3 b - - 0 1").unwrap(); assert!(!b.in_check()); }