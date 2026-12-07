use rust_chess::board::Board;
use rust_chess::book::book_move;

#[test]
fn start_position_has_book_move()  {
    let mut b = Board::startpos();
    let m = book_move(&mut b).expect("book");
        assert_eq!(m.to_uci(), "e2e4");
}

#[test]
fn book_continues_along_known_line() {
    let mut b = Board::startpos();
    for text in ["e2e4", "e7e5"] {
        let m = b.parse_move(text).expect("legal move");
        b.make_move(m);
    }
    let m = book_move(&mut b).expect("book move after 1.e4 e5");
    assert_eq!(m.to_uci(), "g1f3");
}

#[test]
fn unknown_position_leaves_book() {
    let mut b = Board::startpos();
    for text in ["a2a3", "a7a6", "b2b3", "b7b6"] {
        let m = b.parse_move(text).expect("legal move");
        b.make_move(m);
    }
    assert!(book_move(&mut b).is_none());}