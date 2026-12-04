use crate::board::Board;
use crate::types::*;

pub const MATE: i32 = 30000;

pub fn piece_value(kind: PieceKind) -> i32 {
    match kind {
        PieceKind::Pawn => 100,
        PieceKind::Knight => 320,
        PieceKind::Bishop => 330,
        PieceKind::Rook => 500,
        PieceKind::Queen => 900,
        PieceKind::King => 0,
    }
}

fn centre_bonus(sq: u8) -> i32 {
    let f = (sq % 8) as i32;
    let r = (sq / 8) as i32;
    let df = (2 * f - 7).abs();
    let dr = (2 * r - 7).abs();
    6 - (df + dr)
}

fn advance_bonus(color: Color, sq: u8) -> i32 {
    let r = (sq / 8) as i32;
    match color {
        Color::White => r * 4,
        Color::Black => (7 - r) * 4,
    }
}

impl Board {
    pub fn evaluate(&self) -> i32 {
        let mut score = 0;
        for sq in 0..64u8 {
            if let Some(p) = self.piece_at(sq) {
                let mut v = piece_value(p.kind);
                match p.kind {
                    PieceKind::Pawn => v += advance_bonus(p.color, sq) + centre_bonus(sq),
                    PieceKind::Knight | PieceKind::Bishop => v += centre_bonus(sq) * 3,
                    PieceKind::Queen => v += centre_bonus(sq),
                    _ => {}
                }
                if p.color == Color::White {
                    score += v;
                } else {
                    score -= v;
                }
            }
        }
score += self.bishop_pair_bonus();
score += self.development_bonus();
        if self.side == Color::White {
            score
        } else {
            -score
     }  
}
pub fn development_bonus(&self) -> i32 { let mut s = 0; for sq in 0..64u8 { if let Some(p) = self.piece_at(sq) { if p.kind == PieceKind::Knight || p.kind == PieceKind::Bishop { let home = if p.color == Color::White { 0 } else { 7 }; if (sq / 8) as i32 != home { if p.color == Color::White { s += 15; } else { s -= 15; } } } } } s }
pub fn bishop_pair_bonus(&self) -> i32 { let mut w = 0; let mut b = 0; for sq in 0..64u8 { if let Some(p) = self.piece_at(sq) { if p.kind == PieceKind::Bishop { if p.color == Color::White { w += 1; } else { b += 1; } } } } (if w >= 2 { 40 } else { 0 }) - (if b >= 2 { 40 } else { 0 }) }
}