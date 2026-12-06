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

pub fn is_insufficient_material(b: &Board) -> bool {
    let mut minors = 0;
    let mut bishops = 0;
    let mut colors = 0;
    for sq in 0..64 {
        if let Some(p) = b.squares[sq] {
            match p.kind {
                crate::types::PieceKind::Pawn
                | crate::types::PieceKind::Rook
                | crate::types::PieceKind::Queen => return false,
                crate::types::PieceKind::Bishop => {
                    minors += 1;
                    bishops += 1;
                    colors |= 1 << (sq % 8 + sq / 8) % 2;
                }
                crate::types::PieceKind::Knight => minors += 1,
                crate::types::PieceKind::King => {}
            }
        }
    }
    minors <= 1 || (minors == bishops && colors != 3)
}
