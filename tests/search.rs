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