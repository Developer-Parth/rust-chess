use rust_chess::board::Board;

fn has(fen: &str, uci: &str) -> bool {
let mut b = Board::from_fen(fen).unwrap();
b.legal_moves().iter().any(|m| m.to_uci() == uci)
}

#[test]
fn both_castles_are_generated() {
let f = "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1";
assert!(has(f, "e1g1"));
assert!(has(f, "e1c1"));
}

#[test]
fn castling_blocked_by_attacked_transit_square() {
let f = "4kr2/8/8/8/8/8/8/4K2R w K - 0 1";
assert!(!has(f, "e1g1"));
}

#[test]
fn castling_not_allowed_without_rights() {
let f = "4k3/8/8/8/8/8/8/R3K2R w - - 0 1";
assert!(!has(f, "e1g1"));
assert!(!has(f, "e1c1"));
}

#[test]
fn en_passant_capture_is_generated() {
let f = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1";
assert!(has(f, "e5d6"));
}

#[test]
fn pinned_piece_cannot_leave_the_line() {
let f = "4r1k1/8/8/8/8/8/4N3/4K3 w - - 0 1";
assert!(!has(f, "e2c3"));
}

#[test]
fn check_must_be_answered() {
let mut b = Board::from_fen("4k3/8/8/8/8/8/4r3/R3K3 w - - 0 1").unwrap();
assert!(b.in_check());
assert!(b.legal_moves().iter().all(|m| { let u = m.to_uci(); u.starts_with("e1") || u == "a1a2" }));
}

#[test]
fn promotion_is_generated() {
    let f = "4k3/P7/8/8/8/8/8/4K3 w - - 0 1";
    assert!(has(f, "a7a8q"));
}

#[test]
fn king_cannot_move_into_rook_line() {
    let f = "4k3/8/8/8/8/8/3r4/4K3 w - - 0 1";
    assert!(!has(f, "e1d1"));
    assert!(has(f, "e1f1"));
}

#[test]
fn kingside_castling_is_generated() {
let f = "4k3/8/8/8/8/8/8/4K2R w K - 0 1";
assert!(has(f, "e1g1"));
}

#[test]
fn castling_through_attacked_square_is_illegal() {
let f = "4k3/8/8/8/8/8/5r2/4K2R w K - 0 1";
assert!(!has(f, "e1g1"));
}

#[test]
fn castling_out_of_check_is_illegal() {
let f = "4k3/8/8/8/8/8/4r3/4K2R w K - 0 1";
assert!(!has(f, "e1g1"));
}

#[test]
fn blocked_pawn_cannot_advance() {
let f = "4k3/8/8/8/8/4p3/4P3/4K3 w - - 0 1";
assert!(!has(f, "e2e3"));
assert!(!has(f, "e2e4"));
}

#[test]
fn pawn_double_push_is_generated() {
let f = "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1";
assert!(has(f, "e2e4"));
}


#[test]
fn queenside_castling_is_generated() {
let f = "4k3/8/8/8/8/8/8/R3K3 w Q - 0 1";
assert!(has(f, "e1c1"));
}

#[test]
fn castling_without_rights_is_not_generated() {
let f = "4k3/8/8/8/8/8/8/R3K2R w - - 0 1";
assert!(!has(f, "e1g1"));
assert!(!has(f, "e1c1"));
}

#[test]
fn pinned_rook_cannot_leave_file() {
let f = "4r1k1/8/8/8/8/8/4R3/4K3 w - - 0 1";
assert!(has(f, "e2e5"));
assert!(!has(f, "e2a2"));
}

#[test]
fn king_cannot_step_onto_rook_controlled_rank() {
let f = "7k/8/8/8/8/8/r7/4K3 w - - 0 1";
assert!(!has(f, "e1e2"));
assert!(has(f, "e1d1"));
}

#[test]
fn promotion_generates_queen_and_knight_choices() {
let f = "8/P7/8/8/8/8/8/k6K w - - 0 1";
assert!(has(f, "a7a8q"));
assert!(has(f, "a7a8n"));
assert!(!has(f, "a7a8"));
}


#[test]
fn en_passant_needs_the_target_square() { let without = "4k3/8/8/3pP3/8/8/8/4K3 w - - 0 1"; let with = "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1"; assert!(!has(without, "e5d6")); assert!(has(with, "e5d6")); }

#[test]
fn black_promotion_generates_all_four_pieces() { let f = "4k3/8/8/8/8/8/p7/4K3 b - - 0 1"; assert!(has(f, "a2a1q")); assert!(has(f, "a2a1r")); assert!(has(f, "a2a1b")); assert!(has(f, "a2a1n")); assert!(!has(f, "a2a1")); }

#[test]
fn queenside_castling_blocked_by_piece_on_b_file() { let blocked = "4k3/8/8/8/8/8/8/RN2K3 w Q - 0 1"; let clear = "4k3/8/8/8/8/8/8/R3K3 w Q - 0 1"; assert!(!has(blocked, "e1c1")); assert!(has(clear, "e1c1")); }
#[test]
fn king_cannot_capture_defended_checker() { assert!(!has("4k1b1/8/8/3p4/4K3/8/8/8 w - - 0 1", "e4d5")); }
#[test]
fn en_passant_into_pin_is_not_generated() { assert!(!has("4k3/8/8/r4pPK/8/8/8/8 w - f6 0 1", "g5f6")); }

#[test]
fn knight_moves_generated_from_corner() { let f = "4k3/8/8/8/8/8/8/N3K3 w - - 0 1"; assert!(has(f, "a1b3")); assert!(has(f, "a1c2")); assert!(!has(f, "a1a2")); }

#[test]
fn bishop_blocked_by_own_pawn() { let f = "4k3/8/8/8/8/2P5/1B6/4K3 w - - 0 1"; assert!(has(f, "b2a3")); assert!(!has(f, "b2c3")); }

#[test]
fn pawn_blocked_by_piece_ahead_cannot_advance() { let f = "4k3/8/8/4p3/4P3/8/8/4K3 w - - 0 1"; assert!(!has(f, "e4e5")); assert!(!has(f, "e4d5")); }

#[test]
fn black_both_castles_are_generated() { let f = "r3k2r/8/8/8/8/8/8/4K3 b kq - 0 1"; assert!(has(f, "e8g8")); assert!(has(f, "e8c8")); }

#[test]
fn black_kingside_only_rights_exclude_queenside() { let f = "4k2r/8/8/8/8/8/8/4K3 b k - 0 1"; assert!(has(f, "e8g8")); assert!(!has(f, "e8c8")); }

#[test]
fn rook_slides_stop_before_own_king() { let f = "4k3/8/8/8/8/8/8/R3K3 w - - 0 1"; assert!(has(f, "a1d1")); assert!(has(f, "a1a8")); assert!(!has(f, "a1e1")); }

#[test]
fn queen_captures_blocker_but_cannot_slide_past() { let f = "4k3/8/8/8/8/8/1p6/Q3K3 w - - 0 1"; assert!(has(f, "a1b2")); assert!(has(f, "a1a8")); assert!(!has(f, "a1c3")); }

#[test]
fn king_cannot_step_along_rook_attacked_rank() { let f = "4k3/8/8/8/8/8/r7/4K3 w - - 0 1"; assert!(!has(f, "e1e2")); assert!(!has(f, "e1d2")); assert!(has(f, "e1d1")); assert!(has(f, "e1f1")); }

#[test]
fn king_captures_undefended_adjacent_rook() { let f = "4k3/8/8/8/8/8/4r3/4K3 w - - 0 1"; assert!(has(f, "e1e2")); assert!(has(f, "e1d1")); }

#[test]
fn pinned_rook_moves_only_along_the_pin() { let f = "4r1k1/8/8/8/8/8/4R3/4K3 w - - 0 1"; assert!(has(f, "e2e5")); assert!(has(f, "e2e8")); assert!(!has(f, "e2a2")); }

#[test]
fn pawn_promotes_by_capture_and_by_push() { let f = "1r2k3/P7/8/8/8/8/8/4K3 w - - 0 1"; assert!(has(f, "a7b8q")); assert!(has(f, "a7a8q")); assert!(has(f, "a7a8n")); }

#[test]
fn castling_through_attacked_square_is_not_generated() { let attacked = "4k3/8/8/8/8/5r2/8/4K2R w K - 0 1"; let safe = "4k3/8/8/8/8/r7/8/4K2R w K - 0 1"; assert!(!has(attacked, "e1g1")); assert!(has(safe, "e1g1")); }

#[test]
fn castling_out_of_check_is_not_generated() { let f = "4k3/8/8/8/8/8/4r3/R3K2R w KQ - 0 1"; assert!(!has(f, "e1g1")); assert!(!has(f, "e1c1")); }