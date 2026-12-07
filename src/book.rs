use crate::board::Board;
use crate::types::Move;

const LINES: &[&[&str]] = &[
    &["e2e4", "e7e5", "g1f3", "b8c6", "f1b5"],
    &["e2e4", "e7e5", "g1f3", "b8c6", "f1c4"],
    &["e2e4", "c7c5", "g1f3", "d7d6", "d2d4"],
    &["e2e4", "e7e6", "d2d4", "d7d5"],
    &["e2e4", "c7c6", "d2d4", "d7d5"],
    &["d2d4", "d7d5", "c2c4"],
    &["d2d4", "g8f6", "c2c4", "e7e6", "b1c3"],
    &["g1f3", "d7d5", "g2g3", "g8f6", "f1g2"],
];
pub fn book_move(board: &mut Board) -> Option<Move> {
    let target = board.to_fen();
    for line in LINES {
        let mut b = Board::startpos();
        for text in line.iter() {
            if b.to_fen() == target {
                return board.parse_move(text);
            }
            let m = b.parse_move(text)?;
            b.make_move(m);
        }
    }
    None
}