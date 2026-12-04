use crate::board::Board;
pub fn position_key(b: &Board) -> String {
    format!("{:?}{:?}{}{:?}", b.squares, b.side, b.castling, b.ep)
}
pub fn repetition_count(keys: &[String]) -> usize {
    match keys.last() {
        Some(l) => keys.iter().filter(|k| *k == l).count(),
        None => 0,
    }
}
pub fn is_threefold(keys: &[String]) -> bool {
    repetition_count(keys) >= 3
}
pub fn is_fifty_move(b: &Board) -> bool {
    b.halfmove >= 100
}
