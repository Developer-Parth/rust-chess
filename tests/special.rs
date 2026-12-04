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