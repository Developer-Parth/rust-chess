use rust_chess::board::Board;

fn play(fen: &str, uci: &str) -> String {
let mut b = Board::from_fen(fen).unwrap();
let m = b.legal_moves().into_iter().find(|m| m.to_uci() == uci).unwrap();
b.make_move(m);
b.to_fen()
}

#[test]
fn en_passant_removes_the_captured_pawn() {
let after = play("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3", "e5f6");
assert!(after.starts_with("rnbqkbnr/ppp1p1pp/5P2/3p4/8/8/PPPP1PPP/RNBQKBNR b"));
}

#[test]
fn castling_moves_the_rook() {
let fen = "4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1";
assert!(play(fen, "e1g1").starts_with("4k3/8/8/8/8/8/8/R4RK1 b"));
assert!(play(fen, "e1c1").starts_with("4k3/8/8/8/8/8/8/2KR3R b"));
}

#[test]
fn promotion_offers_all_four_pieces() {
let mut b = Board::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
let ucis: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
for p in ["a7a8q", "a7a8r", "a7a8b", "a7a8n"] {
assert!(ucis.iter().any(|u| u == p));
}
}

#[test]
fn pinned_knight_cannot_move() {
let mut b = Board::from_fen("4r1k1/8/8/8/8/8/4N3/4K3 w - - 0 1").unwrap();
assert!(b.legal_moves().iter().all(|m| !m.to_uci().starts_with("e2")));
}

#[test]
fn castling_through_attacked_square_is_illegal() {
let mut b = Board::from_fen("4k3/8/8/8/8/5r2/8/R3K2R w KQ - 0 1").unwrap();
let ucis: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
assert!(!ucis.iter().any(|u| u == "e1g1"));
assert!(ucis.iter().any(|u| u == "e1c1"));
}

#[test]
fn castling_out_of_check_is_illegal() {
let mut b = Board::from_fen("4k3/8/8/8/8/8/4r3/R3K2R w KQ - 0 1").unwrap();
let ucis: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
assert!(!ucis.iter().any(|u| u == "e1g1" || u == "e1c1"));
}

#[test]
fn en_passant_that_exposes_king_is_illegal() {
let mut b = Board::from_fen("8/8/8/8/k2pP2R/8/8/4K3 b - e3 0 1").unwrap();
let ucis: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
assert!(!ucis.iter().any(|u| u == "d4e3"));
assert!(ucis.iter().any(|u| u == "d4d3"));
}

#[test]
fn promotion_capture_offers_all_four_pieces() {
let mut b = Board::from_fen("r3k3/1P6/8/8/8/8/8/4K3 w - - 0 1").unwrap();
let ucis: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
for p in ["b7a8q", "b7a8r", "b7a8b", "b7a8n"] {
assert!(ucis.iter().any(|u| u == p));
}
}

#[test]
fn queenside_castling_moves_the_rook() {
let after = play("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1c1");
assert_eq!(after, "r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1");
}

#[test]
fn king_move_loses_castling_rights() {
let after = play("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1e2");
assert_eq!(after, "r3k2r/8/8/8/8/8/4K3/R6R b kq - 1 1");
}

#[test]
fn double_pawn_push_sets_en_passant_square() {
let after = play("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", "e2e4");
assert_eq!(after, "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
}

#[test]
fn kingside_castling_moves_the_rook() { let after = play("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "e1g1"); assert_eq!(after, "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1"); }

#[test]
fn black_kingside_castling_moves_the_rook() { let after = play("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1", "e8g8"); assert_eq!(after, "r4rk1/8/8/8/8/8/8/R3K2R w KQ - 1 2"); }

#[test]
fn rook_move_loses_one_castling_right() { let after = play("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "h1h2"); assert_eq!(after, "r3k2r/8/8/8/8/8/7R/R3K3 b Qkq - 1 1"); }

#[test]
fn black_double_push_sets_en_passant_square() { let after = play("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1", "e7e5"); assert_eq!(after, "rnbqkbnr/pppp1ppp/8/4p3/8/8/PPPPPPPP/RNBQKBNR w KQkq e6 0 2"); }


#[test]
fn capturing_corner_rook_strips_both_castling_rights() {
let after = play("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "a1a8");
assert_eq!(after, "R3k2r/8/8/8/8/8/8/4K2R b Kk - 0 1");
}

#[test]
fn en_passant_capture_removes_pawn_and_clears_square() {
let after = play("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "e5d6");
assert_eq!(after, "4k3/8/3P4/8/8/8/8/4K3 b - - 0 1");
}


#[test]
fn non_capture_promotion_to_rook_places_rook() { let after = play("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", "a7a8r"); assert_eq!(after, "R3k3/8/8/8/8/8/8/4K3 b - - 0 1"); }

#[test]
fn en_passant_square_clears_when_not_used() { let after = play("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", "d4d3"); assert_eq!(after, "4k3/8/8/8/4P3/3p4/8/4K3 w - - 0 2"); }

#[test]
fn pawn_move_resets_halfmove_clock() { let after = play("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 5 10", "e2e4"); assert_eq!(after, "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 10"); }


#[test]
fn quiet_king_move_increments_halfmove_clock() { let after = play("4k3/8/8/8/8/8/4P3/4K3 w - - 5 10", "e1d1"); assert_eq!(after, "4k3/8/8/8/8/8/4P3/3K4 b - - 6 10"); }


#[test]
fn advanced_white_pawn_pushes_forward() { let after = play("4k3/8/8/8/4P3/8/8/4K3 w - - 0 1", "e4e5"); assert_eq!(after, "4k3/8/8/4P3/8/8/8/4K3 b - - 0 1"); }

#[test]
fn black_en_passant_capture_removes_white_pawn() { let after = play("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", "d4e3"); assert_eq!(after, "4k3/8/8/8/8/4p3/8/4K3 w - - 0 2"); }

#[test]
fn capture_resets_halfmove_clock() { let after = play("4k3/8/8/3p4/4P3/8/8/4K3 w - - 5 10", "e4d5"); assert_eq!(after, "4k3/8/8/3P4/8/8/8/4K3 b - - 0 10"); }

#[test]
fn black_queenside_castling_moves_the_rook() { let after = play("r3k3/8/8/8/8/8/8/4K3 b q - 0 1", "e8c8"); assert_eq!(after, "2kr4/8/8/8/8/8/8/4K3 w - - 1 2"); }

#[test]
fn black_underpromotion_to_knight_places_knight() { let after = play("4k3/8/8/8/8/8/p7/4K3 b - - 0 1", "a2a1n"); assert_eq!(after, "4k3/8/8/8/8/8/8/n3K3 w - - 0 2"); }