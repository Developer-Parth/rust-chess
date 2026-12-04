use rust_chess::board::Board;

#[test]
fn finds_mate_in_one() {
    let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
    let r = b.search(3);
    assert_eq!(r.best.unwrap().to_uci(), "a1a8");
}

#[test]
fn takes_free_queen() {
    let mut b = Board::from_fen("4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1").unwrap();
    let r = b.search(3);
    assert_eq!(r.best.unwrap().to_uci(), "d1d5");
}

#[test]
fn stalemate_scores_zero() {
    let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    let r = b.search(2);
    assert!(r.best.is_none());
}

#[test]
fn search_restores_the_board() {
let mut b = Board::startpos();
let before = b.to_fen();
b.search(3);
assert_eq!(b.to_fen(), before);
}

#[test]
fn best_move_is_legal() {
let mut b = Board::startpos();
let r = b.search(3);
let best = r.best.unwrap().to_uci();
assert!(b.legal_moves().iter().any(|m| m.to_uci() == best));
}

#[test]
fn deeper_search_visits_more_nodes() {
let mut b = Board::startpos();
let shallow = b.search(2).nodes;
let deep = b.search(3).nodes;
assert!(deep > shallow);
}

#[test]
fn checkmated_side_has_no_best_move() {
let mut b = Board::from_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1").unwrap();
assert!(b.search(2).best.is_none());
}


#[test]
fn captures_free_rook() {
let mut b = Board::from_fen("4k3/8/8/3r4/8/8/3Q4/4K3 w - - 0 1").unwrap();
let r = b.search(3);
assert_eq!(r.best.unwrap().to_uci(), "d2d5");
}

#[test]
fn winning_side_scores_positive() {
let mut b = Board::from_fen("4k3/8/8/8/8/8/8/R3K2R w - - 0 1").unwrap();
assert!(b.search(2).score > 300);
}

#[test]
fn losing_side_scores_negative() {
let mut b = Board::from_fen("r3k2r/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
assert!(b.search(2).score < -300);
}

#[test]
fn search_depth_one_returns_a_move() {
let mut b = Board::startpos();
assert!(b.search(1).best.is_some());
}

#[test]
fn stalemate_side_has_no_best_move() {
    let mut b = Board::from_fen("k7/8/1Q6/8/8/8/8/K7 b - - 0 1").unwrap();
    assert!(b.search(2).best.is_none());
}

#[test]
fn captures_hanging_queen() {
    let mut b = Board::from_fen("4k3/8/8/4q3/8/8/4Q3/4K3 w - - 0 1").unwrap();
    let r = b.search(3);
    assert_eq!(r.best.unwrap().to_uci(), "e2e5");
}

#[test]
fn finds_back_rank_mate_in_one() {
let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1").unwrap();

let r = b.search(2);
assert_eq!(r.best.unwrap().to_uci(), "a1a8");
}

#[test]
fn search_leaves_board_unchanged_and_counts_nodes() {
let mut b = Board::startpos();
let before = b.to_fen();
let r = b.search(3);
assert!(r.nodes > 0);
assert_eq!(b.to_fen(), before);
}

#[test]
fn startpos_search_returns_a_move() { let mut b = Board::startpos(); assert!(b.search(2).best.is_some()); }

#[test]
fn search_checkmated_side_has_no_best_move() { let mut b = Board::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap(); assert!(b.search(2).best.is_none()); }

#[test]
fn deeper_search_keeps_fen_unchanged() { let mut b = Board::startpos(); let before = b.to_fen(); b.search(3); assert_eq!(b.to_fen(), before); }


#[test]
fn black_rook_captures_undefended_queen() {
let mut b = Board::from_fen("3rk3/8/8/8/8/8/3Q4/7K b - - 0 1").unwrap();
let r = b.search(2);
assert_eq!(r.best.unwrap().to_uci(), "d8d2");
}

#[test]
fn stalemated_side_has_no_best_move() {
let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
assert!(b.search(2).best.is_none());
}

#[test]
fn depth_one_best_move_is_legal() {
let mut b = Board::startpos();
let best = b.search(1).best.unwrap().to_uci();
let legal: Vec<String> = b.legal_moves().iter().map(|m| m.to_uci()).collect();
assert!(legal.contains(&best));
}

#[test]
fn queen_back_rank_mate_in_one() { let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/4Q1K1 w - - 0 1").unwrap(); let r = b.search(3); assert_eq!(r.best.unwrap().to_uci(), "e1e8"); }

#[test]
fn white_rook_captures_hanging_queen() { let mut b = Board::from_fen("6k1/8/8/8/q7/8/8/R5K1 w - - 0 1").unwrap(); let r = b.search(3); assert_eq!(r.best.unwrap().to_uci(), "a1a4"); }

#[test]
fn scholars_mate_is_found_in_one() { let mut b = Board::from_fen("r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 0 1").unwrap(); let r = b.search(3); assert_eq!(r.best.unwrap().to_uci(), "h5f7"); }

#[test] fn declines_pawn_grab_that_loses_the_queen() { let mut b = Board::from_fen("4k3/8/4p3/3p4/8/8/8/3QK3 w - - 0 1").unwrap(); let r = b.search(1); assert_ne!(r.best.unwrap().to_uci(), "d1d5"); }