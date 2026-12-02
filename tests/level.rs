use rust_chess::board::Board;
use rust_chess::level::Level;

#[test]
fn every_level_returns_a_legal_move() {
    for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] {
        let mut b = Board::startpos();
        let m = b.choose_move(level).unwrap();
        assert!(b.legal_moves().contains(&m));
    }
}

#[test]
fn hard_and_expert_take_mate() {
    for level in [Level::Hard, Level::Expert] {
        let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
        assert_eq!(b.choose_move(level).unwrap().to_uci(), "a1a8");
    }
}

#[test]
fn no_move_when_mated() {
    let mut b = Board::from_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1").unwrap();
    assert!(b.choose_move(Level::Expert).is_none());
}