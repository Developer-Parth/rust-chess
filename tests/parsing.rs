use rust_chess::board::Board;

fn board(fen: &str) -> Board {
Board::from_fen(fen).unwrap()
}

#[test]
fn parse_accepts_legal_moves_only() {
let mut b = Board::startpos();
assert_eq!(b.parse_move("e2e4").unwrap().to_uci(), "e2e4");
assert_eq!(b.parse_move("g1f3").unwrap().to_uci(), "g1f3");
assert!(b.parse_move("e2e5").is_none());
assert!(b.parse_move("e7e5").is_none());
assert!(b.parse_move("e1e2").is_none());
}

#[test]
fn parse_rejects_malformed_text() {
let mut b = Board::startpos();
assert!(b.parse_move("").is_none());
assert!(b.parse_move("zz").is_none());
assert!(b.parse_move("i2i4").is_none());
assert!(b.parse_move("e2e9").is_none());
}

#[test]
fn parse_handles_promotion_and_castling() {
let mut b = board("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
assert_eq!(b.parse_move("a7a8q").unwrap().to_uci(), "a7a8q");
assert_eq!(b.parse_move("a7a8n").unwrap().to_uci(), "a7a8n");
let mut c = board("4k3/8/8/8/8/8/8/R3K2R w KQ - 0 1");
assert_eq!(c.parse_move("e1g1").unwrap().to_uci(), "e1g1");
assert_eq!(c.parse_move("e1c1").unwrap().to_uci(), "e1c1");
}

#[test]
fn pseudo_moves_match_legal_counts() {
let mut out = Vec::new();
let mut b = Board::startpos();
b.pseudo_moves(&mut out);
assert_eq!(out.len(), 20);
assert_eq!(b.legal_moves().len(), 20);
let mut k = board("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
let mut kout = Vec::new();
k.pseudo_moves(&mut kout);
assert_eq!(kout.len(), 5);
}

#[test]
fn search_finds_back_rank_mate() {
let mut b = board("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1");
let r = b.search(3);
assert_eq!(r.best.unwrap().to_uci(), "a1a8");
assert!(r.score > 1000);
assert!(r.nodes > 0);
}

#[test]
fn parse_rejects_malformed_strings() {
let mut b = Board::startpos();
for s in ["", "e2", "z9z9", "e2e9"] {
assert!(b.parse_move(s).is_none());
}
}

#[test]
fn parse_en_passant_capture_and_apply() {
let mut b = board("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 3");
let m = b.parse_move("e5d6").unwrap();
assert_eq!(m.to_uci(), "e5d6");
b.make_move(m);
assert_eq!(b.to_fen(), "4k3/8/3P4/8/8/8/8/4K3 b - - 0 3");
}

#[test]
fn parse_black_underpromotion() {
let mut b = board("4k3/8/8/8/8/8/p7/4K3 b - - 0 1");
assert_eq!(b.parse_move("a2a1n").unwrap().to_uci(), "a2a1n");
assert_eq!(b.parse_move("a2a1q").unwrap().to_uci(), "a2a1q");
}

#[test]
fn parse_rejects_illegal_move() {
let mut b = Board::startpos();
assert!(b.parse_move("e2e5").is_none());
assert!(b.parse_move("e7e5").is_none());
}

#[test]
fn parse_white_promotion_choices() {
let mut b = board("4k3/P7/8/8/8/8/8/4K3 w - - 0 1");
for s in ["a7a8q", "a7a8r", "a7a8b", "a7a8n"] {
assert_eq!(b.parse_move(s).unwrap().to_uci(), s);
}
}

#[test]
fn parse_castling_and_apply() {
let mut b = board("4k3/8/8/8/8/8/8/4K2R w K - 0 1");
let m = b.parse_move("e1g1").unwrap();
b.make_move(m);
assert_eq!(b.to_fen(), "4k3/8/8/8/8/8/8/5RK1 b - - 1 1");
}

#[test]
fn parse_black_queenside_castling_and_apply() {
let mut b = board("r3k3/8/8/8/8/8/8/4K3 b q - 0 1");
let m = b.parse_move("e8c8").unwrap();
b.make_move(m);
assert_eq!(b.to_fen(), "2kr4/8/8/8/8/8/8/4K3 w - - 1 2");
}

#[test]
fn parse_rejects_malformed_move_strings() {
let mut b = Board::startpos();
assert!(b.parse_move("").is_none());
assert!(b.parse_move("e2").is_none());
assert!(b.parse_move("zz99").is_none());
}


#[test]
fn parse_rejects_move_of_opponent_piece() { let mut b = Board::startpos(); assert!(b.parse_move("e7e5").is_none()); assert!(b.parse_move("e2e4").is_some()); }

#[test]
fn parse_rejects_move_of_pinned_bishop() { let mut b = board("4r1k1/8/8/8/8/8/4B3/4K3 w - - 0 1"); assert!(b.parse_move("e2d3").is_none()); assert!(b.parse_move("e1d1").is_some()); }

#[test]
fn parse_requires_promotion_suffix() { let mut b = board("8/P7/8/8/8/8/8/k6K w - - 0 1"); assert!(b.parse_move("a7a8").is_none()); assert!(b.parse_move("a7a8q").is_some()); }

#[test]
fn parse_knight_move_and_apply_updates_fen() { let mut b = Board::startpos(); let m = b.parse_move("g1f3").unwrap(); b.make_move(m); assert_eq!(b.to_fen(), "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1"); }
#[test]
fn parse_black_kingside_castling_and_apply() { let mut b = board("4k2r/8/8/8/8/8/8/4K3 b k - 0 1"); let m = b.parse_move("e8g8").unwrap(); b.make_move(m); assert_eq!(b.to_fen(), "5rk1/8/8/8/8/8/8/4K3 w - - 1 2"); }
#[test]
fn parse_rejects_castling_without_rights() { let mut b = board("4k2r/8/8/8/8/8/8/4K3 b - - 0 1"); assert!(b.parse_move("e8g8").is_none()); }

#[test]
fn parse_white_en_passant_and_apply() { let mut b = board("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1"); let m = b.parse_move("e5d6").unwrap(); b.make_move(m); assert_eq!(b.to_fen(), "4k3/8/3P4/8/8/8/8/4K3 b - - 0 1"); }

#[test]
fn parse_white_queenside_castling_and_apply() { let mut b = board("4k3/8/8/8/8/8/8/R3K3 w Q - 0 1"); let m = b.parse_move("e1c1").unwrap(); b.make_move(m); assert_eq!(b.to_fen(), "4k3/8/8/8/8/8/8/2KR4 b - - 1 1"); }