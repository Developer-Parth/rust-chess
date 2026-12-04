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